package Math::RiceMath::Conv;

use 5.020;
use strict;
use warnings;
use Carp                         qw(croak);
use Exporter                     qw(import);
use FFI::Platypus::Buffer        qw(scalar_to_buffer);
use Symbol                       qw(qualify_to_ref);
use Math::RiceMath::Conv::Error  ();
use Math::RiceMath::Conv::FFI    ();

our $VERSION   = '0.1.0';
our @EXPORT_OK = ();

# One line per public function: name, argument names, and the order of the C arguments
# when it differs from the order of the argument names.
my @TABLE = (
    [ 'output_len',           [qw(nx nk mode)] ],
    [ 'fft_len',              [qw(nx nk)] ],
    [ 'fft_scratch_len',      [qw(nx nk)] ],
    [ 'oa_block_len',         [qw(nx nk)] ],
    [ 'oa_scratch_len',       [qw(nx nk)] ],
    [ 'stream_scratch_len',   [qw(nk block)] ],
    [ 'wiener_scratch_len',   [qw(ny)] ],
    [ 'circular_convolve',    [qw(x k out)] ],
    [ 'circular_correlate',   [qw(x k out)] ],
    [ 'circular_convolve_2d', [qw(x rows k k_rows out)] ],
    [ 'circular_correlate_2d', [qw(x rows k k_rows out)] ],
    [ 'convolve',             [qw(x k mode out)] ],
    [ 'correlate',            [qw(x k mode out)] ],
    [ 'fftconvolve',  [qw(x k mode out scratch)], [qw(x k mode scratch out)] ],
    [ 'fftcorrelate', [qw(x k mode out scratch)], [qw(x k mode scratch out)] ],
);

my %ARRAY = map { $_ => 1 } qw(x k out scratch);
my %SIZE  = ( f64 => [ 'd', 8 ], f32 => [ 'f', 4 ] );

# Packs one array argument; the buffer is kept in $keep so that its memory lives.
sub _buffer {
    my ( $name, $value, $type, $keep ) = @_;
    my ( $fmt,  $size ) = @{ $SIZE{$type} };
    my $count = scalar @{$value};
    my $bytes;
    if ( $name eq 'x' || $name eq 'k' ) {
        $bytes = pack "${fmt}*", @{$value};
    }
    else {
        my $cells = $name eq 'scratch' ? 2 * $count : $count;
        $bytes = "\0" x ( $cells * $size );
    }
    $keep->{$name} = $bytes . ( "\0" x 16 );
    my ($pointer) = scalar_to_buffer( $keep->{$name} );
    return ( $pointer, $count );
}

sub _marshal {
    my ( $order, $arg, $type, $keep ) = @_;
    my @call;
    for my $name ( @{$order} ) {
        if ( $ARRAY{$name} ) {
            push @call, _buffer( $name, $arg->{$name}, $type, $keep );
        }
        else {
            push @call, $arg->{$name};
        }
    }
    return @call;
}

sub _throw {
    my ( $detail, $code ) = @_;
    my $set  = $detail->set;
    my %args = (
        status => $code,
        kind   => $code & 0xFF,
        field  => $detail->field,
        reason => $detail->reason,
    );
    $args{position} = ( $code >> 8 ) - 1 if $code >= 256;
    my %bits = ( expected => 1, found => 2, index => 4, expected_value => 8, found_value => 16 );
    for my $name ( keys %bits ) {
        $args{$name} = $detail->$name if $set & $bits{$name};
    }
    Math::RiceMath::Conv::Error->throw(%args);
}

sub _types {
    my ($order) = @_;
    my @types = map { $ARRAY{$_} ? ( 'opaque', 'size_t' ) : $_ eq 'mode' ? 'sint32' : 'size_t' }
        @{$order};
    return [ @types, 'size_t*', 'detail_t' ];
}

sub _make {
    my ( $name, $names, $order, $type ) = @_;
    my $c_name = 'rm_conv_' . $name . ( $type eq 'f32' ? '_f32' : q{} );
    my $call;
    return sub {
        my @in = @_;
        croak "$name takes " . scalar @{$names} . ' arguments' if @in != @{$names};
        my %arg;
        @arg{ @{$names} } = @in;
        $call //= Math::RiceMath::Conv::FFI::function( $c_name, _types($order) );
        my %keep;
        my @call    = _marshal( $order, \%arg, $type, \%keep );
        my $written = 0;
        my $detail  = Math::RiceMath::Conv::FFI::Detail->new;
        my $code    = $call->call( @call, \$written, $detail );
        _throw( $detail, $code ) if $code != 0;
        if ( $arg{out} ) {
            my $fmt = $SIZE{$type}[0];
            @{ $arg{out} } = unpack "${fmt}$written", $keep{out};
        }
        return $written;
    };
}

for my $row (@TABLE) {
    my ( $name, $names, $order ) = @{$row};
    for my $type (qw(f64 f32)) {
        my $public = $name . ( $type eq 'f32' ? '_f32' : q{} );
        my $glob   = qualify_to_ref( $public, __PACKAGE__ );
        *{$glob} = _make( $name, $names, $order // $names, $type );
        push @EXPORT_OK, $public;
    }
}

1;

__END__

=head1 NAME

Math::RiceMath::Conv - Convolution and correlation through the RiceMath C library

=head1 SYNOPSIS

    use Math::RiceMath::Conv qw(convolve output_len);

    my $n   = output_len( 3, 2, 0 );
    my @out = (0) x $n;
    convolve( [ 1, 2, 3 ], [ 0.5, 1 ], 0, \@out );

=head1 DESCRIPTION

Each function calls the C library with FFI::Platypus. Each function has an
C<_f32> twin that uses single precision. A list argument is an array reference.
The C<out> argument is an array reference that the caller sizes: its length is
the capacity, and the function replaces its content with the written values.
The C<scratch> argument is an array reference too: its length is the number of
complex cells, and its content is not used. A function returns the count of
written values; a length function returns the length. The modes are 0 (full),
1 (same) and 2 (valid). The library path is in L<Math::RiceMath::Conv::FFI>.

=head1 FUNCTIONS

=head2 output_len

C<output_len(nx, nk, mode)> returns the output length.

=head2 output_len_f32

The single precision twin of C<output_len>.

=head2 fft_len

C<fft_len(nx, nk)> returns the FFT length.

=head2 fft_len_f32

The single precision twin of C<fft_len>.

=head2 fft_scratch_len

C<fft_scratch_len(nx, nk)> returns the scratch length for C<fftconvolve>.

=head2 fft_scratch_len_f32

The single precision twin of C<fft_scratch_len>.

=head2 oa_block_len

C<oa_block_len(nx, nk)> returns the overlap-add block length.

=head2 oa_block_len_f32

The single precision twin of C<oa_block_len>.

=head2 oa_scratch_len

C<oa_scratch_len(nx, nk)> returns the overlap-add scratch length.

=head2 oa_scratch_len_f32

The single precision twin of C<oa_scratch_len>.

=head2 stream_scratch_len

C<stream_scratch_len(nk, block)> returns the stream scratch length.

=head2 stream_scratch_len_f32

The single precision twin of C<stream_scratch_len>.

=head2 wiener_scratch_len

C<wiener_scratch_len(ny)> returns the Wiener scratch length.

=head2 wiener_scratch_len_f32

The single precision twin of C<wiener_scratch_len>.

=head2 circular_convolve

C<circular_convolve(x, k, out)> makes the circular convolution.

=head2 circular_convolve_f32

The single precision twin of C<circular_convolve>.

=head2 circular_correlate

C<circular_correlate(x, k, out)> makes the circular correlation.

=head2 circular_correlate_f32

The single precision twin of C<circular_correlate>.

=head2 circular_convolve_2d

C<circular_convolve_2d(x, rows, k, k_rows, out)> makes the 2D circular convolution.

=head2 circular_convolve_2d_f32

The single precision twin of C<circular_convolve_2d>.

=head2 circular_correlate_2d

C<circular_correlate_2d(x, rows, k, k_rows, out)> makes the 2D circular correlation.

=head2 circular_correlate_2d_f32

The single precision twin of C<circular_correlate_2d>.

=head2 convolve

C<convolve(x, k, mode, out)> makes the direct convolution.

=head2 convolve_f32

The single precision twin of C<convolve>.

=head2 correlate

C<correlate(x, k, mode, out)> makes the direct correlation.

=head2 correlate_f32

The single precision twin of C<correlate>.

=head2 fftconvolve

C<fftconvolve(x, k, mode, out, scratch)> makes the FFT convolution.

=head2 fftconvolve_f32

The single precision twin of C<fftconvolve>.

=head2 fftcorrelate

C<fftcorrelate(x, k, mode, out, scratch)> makes the FFT correlation.

=head2 fftcorrelate_f32

The single precision twin of C<fftcorrelate>.

=head1 ERRORS

A non-zero code of the C library throws an object of a subclass of
L<Math::RiceMath::Conv::Error>: C<InvalidInput>, C<NoValue>, C<NullPointer>,
C<Panic> or C<UnknownError>. The object holds C<status>, C<kind>, C<kind_name>,
C<field>, C<reason>, C<position> and the number fields that the C detail sets.
When the C library file is missing, the call throws C<LibraryNotFound>.

=head1 LICENSE

MIT OR Apache-2.0. You may use this distribution under either license.

=cut
