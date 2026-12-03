package Math::RiceMath::Conv;

use 5.020;
use strict;
use warnings;
use Carp                        qw(croak);
use Exporter                    qw(import);
use Symbol                      qw(qualify_to_ref);
use Math::RiceMath::Conv::Error ();
use Math::RiceMath::Conv::FFI   ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# Row: name, argument names, C argument order if different.
my @TABLE = (
    [ 'output_len',            [qw(nx nk mode)] ],
    [ 'fft_len',               [qw(nx nk)] ],
    [ 'fft_scratch_len',       [qw(nx nk)] ],
    [ 'oa_block_len',          [qw(nx nk)] ],
    [ 'oa_scratch_len',        [qw(nx nk)] ],
    [ 'stream_scratch_len',    [qw(nk block)] ],
    [ 'wiener_scratch_len',    [qw(ny)] ],
    [ 'circular_convolve',     [qw(x k out)] ],
    [ 'circular_correlate',    [qw(x k out)] ],
    [ 'circular_convolve_2d',  [qw(x rows k k_rows out)] ],
    [ 'circular_correlate_2d', [qw(x rows k k_rows out)] ],
    [ 'convolve',              [qw(x k mode out)] ],
    [ 'correlate',             [qw(x k mode out)] ],
    [ 'fftconvolve',           [qw(x k mode out scratch)], [qw(x k mode scratch out)] ],
    [ 'fftcorrelate',          [qw(x k mode out scratch)], [qw(x k mode scratch out)] ],
    [ 'method_cost',           [qw(method nx nk complex)] ],
    [ 'choose_method',         [qw(nx nk complex finite)] ],
    [ 'oaconvolve',            [qw(x k mode out scratch)],      [qw(x k mode scratch out)] ],
    [ 'oacorrelate',           [qw(x k mode out scratch)],      [qw(x k mode scratch out)] ],
    [ 'convolve_auto',         [qw(x k mode out scratch)],      [qw(x k mode scratch out)] ],
    [ 'correlate_auto',        [qw(x k mode out scratch)],      [qw(x k mode scratch out)] ],
    [ 'convolve_batch',        [qw(x lens k mode out scratch)], [qw(x lens k mode scratch out)] ],
    [ 'correlate_batch',       [qw(x lens k mode out scratch)], [qw(x lens k mode scratch out)] ],
    [   'convolve_axis', [qw(x shape axis k mode out scratch lane)],
        [qw(x shape axis k mode scratch lane out)]
    ],
    [   'correlate_axis', [qw(x shape axis k mode out scratch lane)],
        [qw(x shape axis k mode scratch lane out)]
    ],
    [ 'overlap_save', [qw(x k block out scratch history)], [qw(x k block scratch history out)] ],
    [ 'direct_fir',   [qw(x k out history)],               [qw(x k history out)] ],
    [ 'wiener_deconvolve',     [qw(y k snr out scratch)],  [qw(y k snr scratch out)] ],
    [ 'wiener_deconvolve_nsr', [qw(y k nsr out scratch)],  [qw(y k nsr scratch out)] ],
    [ 'tikhonov_gcv',          [qw(y k lambda scratch)] ],
    [ 'richardson_lucy',       [qw(y k iterations out scratch)], [qw(y k iterations scratch out)] ],
);
my %ARRAY = map { $_ => 1 } qw(x y k nsr out scratch history lens shape lane);
my %SIZE  = ( f64 => [ 'd', 8 ], f32 => [ 'f', 4 ] );
my %BITS  = ( expected => 1, found => 2, index => 4, expected_value => 8, found_value => 16 );

sub _buffer {
    my ( $name, $value, $type, $keep, $real_scratch ) = @_;
    my ( $fmt, $size ) = @{ $SIZE{$type} };
    ( $fmt, $size ) = ( 'J', length pack 'J', 0 ) if $name =~ /\A(?:lens|shape)\z/x;
    my $count = scalar @{$value};
    croak 'shape must contain two dimensions' if $name eq 'shape' && $count != 2;
    my $cells = $name eq 'scratch' && !$real_scratch ? 2 * $count : $count;
    $keep->{$name}
        = ( $name =~ /\A(?:x|y|k|nsr|history|lens|shape)\z/x
        ? pack( "${fmt}*", @{$value} )
        : "\0" x ( $cells * $size ) )
        . ( "\0" x 16 );
    require FFI::Platypus::Buffer;
    my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer( $keep->{$name} );
    return $name eq 'shape' ? ($pointer) : ( $pointer, $count );
}

sub _types {
    my ( $name, $real ) = @_;
    return ('opaque')             if $name eq 'shape';
    return ( 'opaque', 'size_t' ) if $ARRAY{$name};
    return 'sint32'               if $name =~ /\A(?:mode|method|complex|finite)\z/x;
    return $real                  if $name =~ /\A(?:snr|lambda)\z/x;
    return 'size_t';
}

sub _throw {
    my ( $detail, $code ) = @_;
    my %args = (
        status => $code,
        kind   => $code & 0xFF,
        field  => $detail->field,
        reason => $detail->reason
    );
    $args{$_} =~ s/\0.*\z//sx for qw(field reason);
    $args{position} = ( $code >> 8 ) - 1 if $code >= 256;
    for my $name ( keys %BITS ) {
        $args{$name} = $detail->$name if $detail->set & $BITS{$name};
    }
    return Math::RiceMath::Conv::Error->throw(%args);
}

sub _make {
    my ( $name, $names, $order, $type ) = @_;
    my $c_name = "rm_conv_$name" . ( $type eq 'f32' ? '_f32' : q{} );
    my $real   = $type eq 'f32' ? 'float' : 'double';
    my @types  = map { _types( $_, $real ) } @{$order};
    my %result = ( choose_method => 'sint32*', tikhonov_gcv => "$real*" );
    my $result = $result{$name} // 'size_t*';
    my $call;
    return sub {
        croak "$name takes " . scalar @{$names} . ' arguments' if @_ != @{$names};
        my %arg;
        @arg{ @{$names} } = @_;
        $call //= Math::RiceMath::Conv::FFI::function( $c_name, [ @types, $result, 'detail_t' ] );
        my ( %keep, $written );
        my @call = map {
            $ARRAY{$_}
                ? _buffer( $_, $arg{$_}, $type, \%keep, $name eq 'richardson_lucy' )
                : $arg{$_}
        } @{$order};
        my $detail = Math::RiceMath::Conv::FFI::Detail->new;
        my $code   = $call->call( @call, \$written, $detail );
        _throw( $detail, $code ) if $code != 0;
        @{ $arg{out} } = unpack "$SIZE{$type}[0]$written", $keep{out} if $arg{out};
        if ( $arg{history} ) {
            my $n = scalar @{ $arg{history} };
            @{ $arg{history} } = unpack "$SIZE{$type}[0]$n", $keep{history};
        }
        return $written;
    };
}
for my $row (@TABLE) {
    my ( $name, $names, $order ) = @{$row};
    for my $type (qw(f64 f32)) {
        my $public = $name . ( $type eq 'f32' ? '_f32' : q{} );
        *{ qualify_to_ref( $public, __PACKAGE__ ) }
            = _make( $name, $names, $order // $names, $type );
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Conv - Convolution and correlation through the RiceMath C library

=head1 DESCRIPTION

Each function has an C<_f32> twin. List arguments are array references; C<out>
is sized by the caller and replaced. C<scratch> counts complex cells except for
C<richardson_lucy>, which uses real cells. Sample-writing functions return the
written count; length, method and GCV functions return a scalar value.
Modes: 0 full, 1 same, 2 valid.

=head1 FUNCTIONS

=over 4

=item output_len(nx, nk, mode), fft_len(nx, nk), fft_scratch_len(nx, nk), oa_block_len(nx, nk), oa_scratch_len(nx, nk), stream_scratch_len(nk, block), wiener_scratch_len(ny), circular_convolve(x, k, out), circular_correlate(x, k, out), circular_convolve_2d(x, rows, k, k_rows, out), circular_correlate_2d(x, rows, k, k_rows, out), convolve(x, k, mode, out), correlate(x, k, mode, out), fftconvolve(x, k, mode, out, scratch), fftcorrelate(x, k, mode, out, scratch)

=back

=head2 Method selection

=over 4

=item method_cost(method, nx, nk, complex), choose_method(nx, nk, complex, finite)

Return the operation cost or selected method code. Methods: 0 direct, 1 FFT,
2 overlap-add. C<complex> and C<finite> are boolean integer flags.

=back

=head2 Overlap-add and automatic convolution

=over 4

=item oaconvolve(x, k, mode, out, scratch), oacorrelate(x, k, mode, out, scratch)

=item convolve_auto(x, k, mode, out, scratch), correlate_auto(x, k, mode, out, scratch)

=item convolve_batch(x, lens, k, mode, out, scratch), correlate_batch(x, lens, k, mode, out, scratch)

=item convolve_axis(x, shape, axis, k, mode, out, scratch, lane), correlate_axis(x, shape, axis, k, mode, out, scratch, lane)

Return the written count. C<lens> contains signal lengths; C<shape> contains
exactly two dimensions. C<axis> selects dimension 0 or 1. C<lane> counts real
cells; C<scratch> counts complex cells. Workspace contents are unspecified.

=back

=head2 Streaming and deconvolution

=over 4

=item overlap_save(x, k, block, out, scratch, history), direct_fir(x, k, out, history)

Compute the full one-shot convolution and return its written count. C<history>
has exactly C<k> length minus one real cells and is reset to zero on success.

=item wiener_deconvolve(y, k, snr, out, scratch), wiener_deconvolve_nsr(y, k, nsr, out, scratch)

Return the written count. C<snr> is a positive real scalar; C<nsr> is an array
of positive real values, one per frequency. C<y> length is a power of two.

=item tikhonov_gcv(y, k, lambda, scratch)

Return the real generalized cross-validation value for positive C<lambda>.

=item richardson_lucy(y, k, iterations, out, scratch)

Return the written count after C<iterations> updates. This function uses real
scratch cells; all other functions in this group use complex scratch cells.
Each function above also has an C<_f32> twin with the same arguments.

=back

=head1 ERRORS

A non-zero C code throws a subclass of L<Math::RiceMath::Conv::Error>
(C<InvalidInput>, C<NoValue>, C<NullPointer>, C<Panic>, C<UnknownError>); a
missing C library throws C<LibraryNotFound>.

=cut
