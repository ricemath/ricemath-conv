package Math::RiceMath::Conv;

use 5.020;
use strict;
use warnings;
use Carp                  qw(croak);
use Exporter              qw(import);
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Symbol                qw(qualify_to_ref);
use Math::RiceMath::Conv::Error ();
use Math::RiceMath::Conv::FFI ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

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
    [ 'fftconvolve',  [qw(x k mode out scratch)], [qw(x k mode scratch out)] ],
    [ 'fftcorrelate', [qw(x k mode out scratch)], [qw(x k mode scratch out)] ],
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
    $keep->{$name} = ( $name =~ /\A[xk]\z/x ? pack( "${fmt}*", @{$value} ) : "\0" x ( $cells * $size ) ) . ( "\0" x 16 );
    return ( scalar_to_buffer( $keep->{$name} ), $count );
}

sub _throw {
    my ( $detail, $code ) = @_;
    my %args = ( status => $code, kind => $code & 0xFF, field => $detail->field, reason => $detail->reason );
    $args{position} = ( $code >> 8 ) - 1 if $code >= 256;
    for my $name ( keys %BITS ) {
        $args{$name} = $detail->$name if $detail->set & $BITS{$name};
    }
    Math::RiceMath::Conv::Error->throw(%args);
}

sub _make {
    my ( $name, $names, $order, $type ) = @_;
    my $c_name = "rm_conv_$name" . ( $type eq 'f32' ? '_f32' : q{} );
    my @types  = map { $ARRAY{$_} ? ( 'opaque', 'size_t' ) : $_ eq 'mode' ? 'sint32' : 'size_t' } @{$order};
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
        *{ qualify_to_ref( $public, __PACKAGE__ ) } = _make( $name, $names, $order // $names, $type );
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Conv - Convolution and correlation through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Conv qw(convolve output_len);
    my @out = (0) x output_len( 3, 2, 0 );
    convolve( [ 1, 2, 3 ], [ 0.5, 1 ], 0, \@out );

=head1 DESCRIPTION

Each function calls the C library with FFI::Platypus and has an C<_f32> twin
for single precision. A list argument is an array reference. C<out> is an array
reference that the caller sizes: its length is the capacity, and the call
replaces its content with the written values. C<scratch> is an array reference
too: its length is the count of complex cells; its content is not used. A
function returns the count of written values (a length function returns the
length). Modes: 0 full, 1 same, 2 valid. The arguments are C<output_len(nx, nk,
mode)>, C<fft_len(nx, nk)>, C<fft_scratch_len(nx, nk)>, C<oa_block_len(nx, nk)>,
C<oa_scratch_len(nx, nk)>, C<stream_scratch_len(nk, block)>,
C<wiener_scratch_len(ny)>, C<circular_convolve(x, k, out)>,
C<circular_correlate(x, k, out)>, C<circular_convolve_2d(x, rows, k, k_rows,
out)>, C<circular_correlate_2d(x, rows, k, k_rows, out)>, C<convolve(x, k, mode,
out)>, C<correlate(x, k, mode, out)>, C<fftconvolve(x, k, mode, out, scratch)>
and C<fftcorrelate(x, k, mode, out, scratch)>.

=head1 FUNCTIONS

=head2 output_len

=head2 output_len_f32

=head2 fft_len

=head2 fft_len_f32

=head2 fft_scratch_len

=head2 fft_scratch_len_f32

=head2 oa_block_len

=head2 oa_block_len_f32

=head2 oa_scratch_len

=head2 oa_scratch_len_f32

=head2 stream_scratch_len

=head2 stream_scratch_len_f32

=head2 wiener_scratch_len

=head2 wiener_scratch_len_f32

=head2 circular_convolve

=head2 circular_convolve_f32

=head2 circular_correlate

=head2 circular_correlate_f32

=head2 circular_convolve_2d

=head2 circular_convolve_2d_f32

=head2 circular_correlate_2d

=head2 circular_correlate_2d_f32

=head2 convolve

=head2 convolve_f32

=head2 correlate

=head2 correlate_f32

=head2 fftconvolve

=head2 fftconvolve_f32

=head2 fftcorrelate

=head2 fftcorrelate_f32

The C<_f32> names are the single precision twins. See DESCRIPTION for the arguments.

=head1 ERRORS

A non-zero code of the C library throws an object of a subclass of
L<Math::RiceMath::Conv::Error>: C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> or C<UnknownError>. It holds C<status>, C<kind>, C<kind_name>,
C<field>, C<reason>, C<position> and the number fields that the C detail sets.
A missing C library throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0.

=cut
