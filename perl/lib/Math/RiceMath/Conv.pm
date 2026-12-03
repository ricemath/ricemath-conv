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

sub _buffer_pointer {
    my ($data) = @_;
    require FFI::Platypus::Buffer;
    return FFI::Platypus::Buffer::scalar_to_buffer($data);
}

# One row per function: name, argument names, and the C argument order if it differs.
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
);
my %ARRAY = map { $_ => 1 } qw(x k out scratch);
my %SIZE  = ( f64 => [ 'd', 8 ], f32 => [ 'f', 4 ] );
my %BITS  = ( expected => 1, found => 2, index => 4, expected_value => 8, found_value => 16 );

# Packs one array argument into $keep (the memory lives while the call runs).
sub _buffer {
    my ( $name, $value, $type, $keep ) = @_;
    my ( $fmt, $size ) = @{ $SIZE{$type} };
    my $count = scalar @{$value};
    my $cells = $name eq 'scratch' ? 2 * $count : $count;
    $keep->{$name}
        = ( $name =~ /\A[xk]\z/x ? pack( "${fmt}*", @{$value} ) : "\0" x ( $cells * $size ) )
        . ( "\0" x 16 );
    my ($pointer) = _buffer_pointer( $keep->{$name} );
    return ( $pointer, $count );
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
    my @types  = map { $ARRAY{$_} ? ( 'opaque', 'size_t' ) : $_ eq 'mode' ? 'sint32' : 'size_t' }
        @{$order};
    my $call;
    return sub {
        croak "$name takes " . scalar @{$names} . ' arguments' if @_ != @{$names};
        my %arg;
        @arg{ @{$names} } = @_;
        $call //= Math::RiceMath::Conv::FFI::function( $c_name, [ @types, 'size_t*', 'detail_t' ] );
        my ( %keep, $written );
        my @call = map { $ARRAY{$_} ? _buffer( $_, $arg{$_}, $type, \%keep ) : $arg{$_} } @{$order};
        my $detail = Math::RiceMath::Conv::FFI::Detail->new;
        my $code   = $call->call( @call, \$written, $detail );
        _throw( $detail, $code ) if $code != 0;
        @{ $arg{out} } = unpack "$SIZE{$type}[0]$written", $keep{out} if $arg{out};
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

Each function calls the C library with FFI::Platypus and has an C<_f32> twin.
A list argument is an array reference. C<out> is an array reference that the
caller sizes; the call replaces its content. C<scratch> is an array reference
whose length is the count of complex cells. A function returns the count of
written values. Modes: 0 full, 1 same, 2 valid.

=head1 FUNCTIONS

=over 4

=item output_len(nx, nk, mode), fft_len(nx, nk), fft_scratch_len(nx, nk), oa_block_len(nx, nk), oa_scratch_len(nx, nk), stream_scratch_len(nk, block), wiener_scratch_len(ny)

Length functions; each has an C<_f32> twin.

=item circular_convolve(x, k, out), circular_correlate(x, k, out), circular_convolve_2d(x, rows, k, k_rows, out), circular_correlate_2d(x, rows, k, k_rows, out)

Circular functions; each has an C<_f32> twin.

=item convolve(x, k, mode, out), correlate(x, k, mode, out), fftconvolve(x, k, mode, out, scratch), fftcorrelate(x, k, mode, out, scratch)

Direct and FFT functions; each has an C<_f32> twin.

=back

=head1 ERRORS

A non-zero code of the C library throws a subclass of
L<Math::RiceMath::Conv::Error>: C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> or C<UnknownError>. A missing C library throws C<LibraryNotFound>.

=cut
