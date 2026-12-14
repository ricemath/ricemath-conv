package Math::RiceMath::Conv;

use 5.020;
use strict;
use warnings;
use Carp                        qw(croak);
use Exporter                    qw(import);
use Symbol                      qw(qualify_to_ref);
use Math::RiceMath::Conv::Error ();
use Math::RiceMath::Conv::FFI   ();

our $VERSION   = 'v0.1.1';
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
    $keep->{$name} = (
        $name =~ /\A(?:x|y|k|nsr|history|lens|shape)\z/x
        ? pack( "${fmt}*", @{$value} )
        : "\0" x ( $cells * $size )
    ) . ( "\0" x 16 );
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

Math::RiceMath::Conv - Discrete convolution, correlation and signal recovery

=head1 VERSION

Version v0.1.1.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Conv qw(output_len convolve correlate);

    my @x = (1, 2, 3);
    my @k = (0, 1, 0.5);
    my @out = (0) x output_len(scalar @x, scalar @k, 0);
    my $n = convolve(\@x, \@k, 0, \@out);
    print "convolve ($n): @out\n";
    $n = correlate(\@x, \@k, 0, \@out);
    print "correlate ($n): @out\n";

This prints C<convolve (5): 0 1 2.5 4 1.5> and
C<correlate (5): 0.5 2 3.5 3 0> on separate lines.

=head1 DESCRIPTION

This module filters lists of real measurements with discrete convolution.
It finds pattern matches with correlation.
It estimates signals before filtering with regularized deconvolution.
It supports repeating signals, grids, batches and one-shot stream filters.
The functions call the verified Rust core through the C shared library
C<ricemath-conv-capi> via L<FFI::Platypus>.
Get prebuilt libraries from L<https://github.com/ricemath/ricemath-conv/releases>.
Set C<RICEMATH_CONV_LIB> to select a library file.

=head1 INSTALLATION

Use Perl 5.20 or newer and FFI::Platypus 2.00 or newer.
Install a prebuilt C<ricemath-conv-capi> shared library from
L<https://github.com/ricemath/ricemath-conv/releases>.
Make it available to the system library loader.
Alternatively, set C<RICEMATH_CONV_LIB> to its file path.
Then install the Perl module:

    cpanm Math::RiceMath::Conv

The library names are C<libricemath_conv_capi.so> on Linux,
C<libricemath_conv_capi.dylib> on macOS, and C<ricemath_conv_capi.dll>
or C<libricemath_conv_capi.dll> on Windows.
To build the native library from a checkout, run:

    cargo build --release -p ricemath-conv-capi

=head1 EXPORTS

Nothing is exported by default.
Select names from C<@Math::RiceMath::Conv::EXPORT_OK>:

    use Math::RiceMath::Conv qw(convolve convolve_f32 output_len);

=head1 FUNCTIONS

List arguments are array references.
Lengths and counts are native unsigned C<size_t> whole numbers.
Modes are C<0> (full), C<1> (same), and C<2> (valid).
Full returns all samples. Same keeps the signal length, starting at
C<int((nk - 1) / 2)> in the full result. Valid requires the kernel to fit.
Allocate C<out>, C<scratch>, C<history> and C<lane> before the call.
On success, C<out> is replaced with exactly the written samples.
Scratch and lane contents have no specified meaning after a call.
Scratch lengths count complex cells, except for C<richardson_lucy>.
The Perl sample arrays contain real numbers only.

Each function below throws C<Math::RiceMath::Conv::Error::InvalidInput>
for a violated domain or a short buffer.
A required length beyond C<size_t> throws C<Math::RiceMath::Conv::Error::NoValue>.
These rules apply to the C<_f32> variants too.
See L</ERRORS> for loader errors, other C failures and Perl argument errors.
Each C<_f32> section inherits the named base function's domains and errors.
The examples use the imports they name.
The sample examples use C<show> to print the count and samples:

    use 5.020;
    sub show { my ($n, $out) = @_; say "$n: ", join ' ', @{$out}; }

=head2 convolve

=over 4

=item convolve(\@x, \@k, $mode, \@out)

Combines nearby measurements with your chosen weights. Use it to smooth a record or apply a known filter.
Returns the number of samples written to C<out>, for the chosen mode.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar
@k, mode)> samples. Domain and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(convolve);
    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5;
    my $n = convolve(\@x, \@k, 0, \@out);
    show($n, \@out);

=back

=head2 convolve_f32

Single precision form of L</convolve>. Use the same inputs, limits, return type and errors.
Replace C<convolve> with C<convolve_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 correlate

=over 4

=item correlate(\@x, \@k, $mode, \@out)

Shows where a known pattern matches your measurements. Use it to compare the pattern at each possible shift.
Returns the number of samples written to C<out>, for the chosen mode.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar
@k, mode)> samples. Domain and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(correlate);
    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5;
    my $n = correlate(\@x, \@k, 0, \@out);
    show($n, \@out);

=back

=head2 correlate_f32

Single precision form of L</correlate>. Use the same inputs, limits, return type and errors.
Replace C<correlate> with C<correlate_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 fftconvolve

=over 4

=item fftconvolve(\@x, \@k, $mode, \@out, \@scratch)

Applies your filter to a whole signal with a fast transform. Use it when direct filtering would need too many
sums. Returns the number of samples written to C<out>, for the chosen mode.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar
@k, mode)> samples. C<scratch>: at least C<fft_scratch_len(scalar @x, scalar @k)>. Domain and buffer violations
throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(fftconvolve fft_scratch_len);
    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5; my @scratch = (0) x fft_scratch_len(3, 3);
    my $n = fftconvolve(\@x, \@k, 0, \@out, \@scratch);
    show($n, \@out);

=back

=head2 fftconvolve_f32

Single precision form of L</fftconvolve>. Use the same inputs, limits, return type and errors.
Replace C<fftconvolve> with C<fftconvolve_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 fftcorrelate

=over 4

=item fftcorrelate(\@x, \@k, $mode, \@out, \@scratch)

Compares a pattern with a whole signal with a fast transform. Use it to search a long record for a match.
Returns the number of samples written to C<out>, for the chosen mode.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar
@k, mode)> samples. C<scratch>: at least C<fft_scratch_len(scalar @x, scalar @k)>. Domain and buffer violations
throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(fftcorrelate fft_scratch_len);
    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5; my @scratch = (0) x fft_scratch_len(3, 3);
    my $n = fftcorrelate(\@x, \@k, 0, \@out, \@scratch);
    show($n, \@out);

=back

=head2 fftcorrelate_f32

Single precision form of L</fftcorrelate>. Use the same inputs, limits, return type and errors.
Replace C<fftcorrelate> with C<fftcorrelate_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 oaconvolve

=over 4

=item oaconvolve(\@x, \@k, $mode, \@out, \@scratch)

Filters a long record in smaller pieces. Use it when the filter is short compared with the record. Returns the
number of samples written to C<out>, for the chosen mode.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar
@k, mode)> samples. C<scratch>: at least C<oa_scratch_len(scalar @x, scalar @k)>. Domain and buffer violations
throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(oaconvolve oa_scratch_len);
    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5; my @scratch = (0) x oa_scratch_len(3, 3);
    my $n = oaconvolve(\@x, \@k, 0, \@out, \@scratch);
    show($n, \@out);

=back

=head2 oaconvolve_f32

Single precision form of L</oaconvolve>. Use the same inputs, limits, return type and errors.
Replace C<oaconvolve> with C<oaconvolve_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 oacorrelate

=over 4

=item oacorrelate(\@x, \@k, $mode, \@out, \@scratch)

Searches a long record for a short pattern in smaller pieces. Use it to avoid one transform of the whole record.
Returns the number of samples written to C<out>, for the chosen mode.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar
@k, mode)> samples. C<scratch>: at least C<oa_scratch_len(scalar @x, scalar @k)>. Domain and buffer violations
throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(oacorrelate oa_scratch_len);
    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5; my @scratch = (0) x oa_scratch_len(3, 3);
    my $n = oacorrelate(\@x, \@k, 0, \@out, \@scratch);
    show($n, \@out);

=back

=head2 oacorrelate_f32

Single precision form of L</oacorrelate>. Use the same inputs, limits, return type and errors.
Replace C<oacorrelate> with C<oacorrelate_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 convolve_auto

=over 4

=item convolve_auto(\@x, \@k, $mode, \@out, \@scratch)

Applies your filter and chooses how to do the work. Use it when you want the library to choose a method from the
input sizes. Returns the number of samples written to C<out>, for the chosen mode.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar
@k, mode)> samples. C<scratch>: at least C<fft_scratch_len(scalar @x, scalar @k)>; required even for a direct
choice. Domain and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(convolve_auto fft_scratch_len);
    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5; my @scratch = (0) x fft_scratch_len(3, 3);
    my $n = convolve_auto(\@x, \@k, 0, \@out, \@scratch);
    show($n, \@out);

=back

=head2 convolve_auto_f32

Single precision form of L</convolve_auto>. Use the same inputs, limits, return type and errors.
Replace C<convolve_auto> with C<convolve_auto_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 correlate_auto

=over 4

=item correlate_auto(\@x, \@k, $mode, \@out, \@scratch)

Finds pattern matches and chooses how to do the work. Use it when you do not want to choose a comparison method.
Returns the number of samples written to C<out>, for the chosen mode.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar
@k, mode)> samples. C<scratch>: at least C<fft_scratch_len(scalar @x, scalar @k)>; required even for a direct
choice. Domain and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(correlate_auto fft_scratch_len);
    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5; my @scratch = (0) x fft_scratch_len(3, 3);
    my $n = correlate_auto(\@x, \@k, 0, \@out, \@scratch);
    show($n, \@out);

=back

=head2 correlate_auto_f32

Single precision form of L</correlate_auto>. Use the same inputs, limits, return type and errors.
Replace C<correlate_auto> with C<correlate_auto_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 circular_convolve

=over 4

=item circular_convolve(\@x, \@k, \@out)

Filters a repeating record. Use it when the end of the record must join its start. Writes and returns C<scalar
@x> samples in C<U·V>.

C<x>: at least one sample; sample values are not restricted. C<k>: nonempty and no longer than C<x>. C<out>: at
least C<scalar @x> samples. Domain and buffer violations throw C<InvalidInput>. Length overflow throws
C<NoValue>.

    use Math::RiceMath::Conv qw(circular_convolve);
    my @x = (1, 2, 3, 4); my @k = (1, 1, 0, 0); my @out = (0) x 4;
    my $n = circular_convolve(\@x, \@k, \@out);
    show($n, \@out);

=back

=head2 circular_convolve_f32

Single precision form of L</circular_convolve>. Use the same inputs, limits, return type and errors.
Replace C<circular_convolve> with C<circular_convolve_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 circular_correlate

=over 4

=item circular_correlate(\@x, \@k, \@out)

Finds pattern matches in a repeating record. It also compares positions that cross the end of the record. Writes
and returns C<scalar @x> samples in C<U·V>.

C<x>: at least one sample; sample values are not restricted. C<k>: nonempty and no longer than C<x>. C<out>: at
least C<scalar @x> samples. Domain and buffer violations throw C<InvalidInput>. Length overflow throws
C<NoValue>.

    use Math::RiceMath::Conv qw(circular_correlate);
    my @x = (1, 2, 3, 4); my @k = (1, 1, 0, 0); my @out = (0) x 4;
    my $n = circular_correlate(\@x, \@k, \@out);
    show($n, \@out);

=back

=head2 circular_correlate_f32

Single precision form of L</circular_correlate>. Use the same inputs, limits, return type and errors.
Replace C<circular_correlate> with C<circular_correlate_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 circular_convolve_2d

=over 4

=item circular_convolve_2d(\@x, $rows, \@k, $k_rows, \@out)

Filters a grid whose opposite edges join. Use it for a repeating surface or image. Writes and returns C<scalar
@x> samples in C<U·V>.

C<x>: sample values are not restricted. C<k>: each grid dimension must fit inside the corresponding signal
dimension. C<out>: at least C<scalar @x> samples. C<rows>: positive and divides C<scalar @x> exactly. C<k_rows>:
positive and divides C<scalar @k> exactly. Domain and buffer violations throw C<InvalidInput>. Length overflow
throws C<NoValue>.

    use Math::RiceMath::Conv qw(circular_convolve_2d);
    my @x = (1, 2, 3, 4); my @k = (1, 1, 0, 0); my @out = (0) x 4;
    my $n = circular_convolve_2d(\@x, 2, \@k, 2, \@out);
    show($n, \@out);

=back

=head2 circular_convolve_2d_f32

Single precision form of L</circular_convolve_2d>. Use the same inputs, limits, return type and errors.
Replace C<circular_convolve_2d> with C<circular_convolve_2d_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 circular_correlate_2d

=over 4

=item circular_correlate_2d(\@x, $rows, \@k, $k_rows, \@out)

Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges. Writes
and returns C<scalar @x> samples in C<U·V>.

C<x>: sample values are not restricted. C<k>: each grid dimension must fit inside the corresponding signal
dimension. C<out>: at least C<scalar @x> samples. C<rows>: positive and divides C<scalar @x> exactly. C<k_rows>:
positive and divides C<scalar @k> exactly. Domain and buffer violations throw C<InvalidInput>. Length overflow
throws C<NoValue>.

    use Math::RiceMath::Conv qw(circular_correlate_2d);
    my @x = (1, 2, 3, 4); my @k = (1, 1, 0, 0); my @out = (0) x 4;
    my $n = circular_correlate_2d(\@x, 2, \@k, 2, \@out);
    show($n, \@out);

=back

=head2 circular_correlate_2d_f32

Single precision form of L</circular_correlate_2d>. Use the same inputs, limits, return type and errors.
Replace C<circular_correlate_2d> with C<circular_correlate_2d_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 convolve_batch

=over 4

=item convolve_batch(\@x, \@lens, \@k, $mode, \@out, \@scratch)

Filters several separate records with one set of weights. Use it when the records have different lengths. Writes
each record result in record order and returns their total sample count.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs the kernel to fit every record. C<out>: space for the sum of C<output_len>
over all records. C<lens>: nonempty, all positive, with a checked sum equal to C<scalar @x>. C<scratch>: at
least C<fft_scratch_len(max(lens), scalar @k)>. Domain and buffer violations throw C<InvalidInput>. Length
overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(convolve_batch fft_scratch_len);
    my @x = (1, 2, 3, 4, 5); my @k = (0, 1, 0.5); my @out = (0) x 9;
    my @scratch = (0) x fft_scratch_len(3, 3);
    my $n = convolve_batch(\@x, [3, 2], \@k, 0, \@out, \@scratch);
    show($n, \@out);

=back

=head2 convolve_batch_f32

Single precision form of L</convolve_batch>. Use the same inputs, limits, return type and errors.
Replace C<convolve_batch> with C<convolve_batch_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 correlate_batch

=over 4

=item correlate_batch(\@x, \@lens, \@k, $mode, \@out, \@scratch)

Finds pattern matches in several separate records with one set of weights. Use it when the records have
different lengths. Writes each record result in record order and returns their total sample count.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs the kernel to fit every record. C<out>: space for the sum of C<output_len>
over all records. C<lens>: nonempty, all positive, with a checked sum equal to C<scalar @x>. C<scratch>: at
least C<fft_scratch_len(max(lens), scalar @k)>. Domain and buffer violations throw C<InvalidInput>. Length
overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(correlate_batch fft_scratch_len);
    my @x = (1, 2, 3, 4, 5); my @k = (0, 1, 0.5); my @out = (0) x 9;
    my @scratch = (0) x fft_scratch_len(3, 3);
    my $n = correlate_batch(\@x, [3, 2], \@k, 0, \@out, \@scratch);
    show($n, \@out);

=back

=head2 correlate_batch_f32

Single precision form of L</correlate_batch>. Use the same inputs, limits, return type and errors.
Replace C<correlate_batch> with C<correlate_batch_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 convolve_axis

=over 4

=item convolve_axis(\@x, \@shape, $axis, \@k, $mode, \@out, \@scratch, \@lane)

Filters each row or column of a grid separately. Use it when you want to work in only one direction. Writes a
row-major grid with the selected dimension replaced by its output length; returns the total sample count.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs the kernel to fit the selected axis. C<out>: at least the product of the
unchanged dimension and C<output_len(shape[axis], scalar @k, mode)>. C<shape>: both positive; their checked
product equals C<scalar @x>. C<axis>: none. C<scratch>: at least C<fft_scratch_len(shape[axis], scalar @k)>.
C<lane>: for axis 0, at least C<shape[0] + m>, where C<m = output_len(shape[0], scalar @k, mode)>; axis 1
accepts an empty buffer. Domain and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(convolve_axis fft_scratch_len);
    my @x = (1, 2, 3, 4, 5, 6); my @k = (1, 1); my @out = (0) x 6;
    my @scratch = (0) x fft_scratch_len(3, 2); my @lane = (0) x 3;
    my $n = convolve_axis(\@x, [2, 3], 1, \@k, 1, \@out, \@scratch, \@lane);
    show($n, \@out);

=back

=head2 convolve_axis_f32

Single precision form of L</convolve_axis>. Use the same inputs, limits, return type and errors.
Replace C<convolve_axis> with C<convolve_axis_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 correlate_axis

=over 4

=item correlate_axis(\@x, \@shape, $axis, \@k, $mode, \@out, \@scratch, \@lane)

Finds pattern matches in each row or column of a grid separately. Use it when you want to work in only one
direction. Writes a row-major grid with the selected dimension replaced by its output length; returns the total
sample count.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<mode>: C<Valid> needs the kernel to fit the selected axis. C<out>: at least the product of the
unchanged dimension and C<output_len(shape[axis], scalar @k, mode)>. C<shape>: both positive; their checked
product equals C<scalar @x>. C<axis>: none. C<scratch>: at least C<fft_scratch_len(shape[axis], scalar @k)>.
C<lane>: for axis 0, at least C<shape[0] + m>, where C<m = output_len(shape[0], scalar @k, mode)>; axis 1
accepts an empty buffer. Domain and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(correlate_axis fft_scratch_len);
    my @x = (1, 2, 3, 4, 5, 6); my @k = (1, 1); my @out = (0) x 6;
    my @scratch = (0) x fft_scratch_len(3, 2); my @lane = (0) x 3;
    my $n = correlate_axis(\@x, [2, 3], 1, \@k, 1, \@out, \@scratch, \@lane);
    show($n, \@out);

=back

=head2 correlate_axis_f32

Single precision form of L</correlate_axis>. Use the same inputs, limits, return type and errors.
Replace C<correlate_axis> with C<correlate_axis_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 overlap_save

=over 4

=item overlap_save(\@x, \@k, $block, \@out, \@scratch, \@history)

Filters a complete record with the stream filter. Use it when you need the full result in one call. Writes and
returns C<scalar @x + scalar @k - 1> samples and resets history.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<out>: at least C<scalar @x + scalar @k - 1> samples. C<history>: exactly C<scalar @k - 1>
elements. C<block>: at least 1. C<scratch>: at least C<stream_scratch_len(scalar @k, block)>. Domain and buffer
violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(overlap_save stream_scratch_len);
    my @x = (1, 2, 3, 4, 5); my @k = (0, 1, 0.5); my @out = (0) x 7;
    my @scratch = (0) x stream_scratch_len(3, 4); my @history = (0, 0);
    my $n = overlap_save(\@x, \@k, 4, \@out, \@scratch, \@history);
    show($n, \@out);

=back

=head2 overlap_save_f32

Single precision form of L</overlap_save>. Use the same inputs, limits, return type and errors.
Replace C<overlap_save> with C<overlap_save_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 direct_fir

=over 4

=item direct_fir(\@x, \@k, \@out, \@history)

Filters a complete record with the stream filter. Use it when you need the full result in one call. Writes and
returns C<scalar @x + scalar @k - 1> samples and resets history.

C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not
restricted. C<out>: at least C<scalar @x + scalar @k - 1> samples. C<history>: exactly C<scalar @k - 1>
elements. Domain and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(direct_fir);
    my @x = (1, 2, 3, 4, 5); my @k = (0, 1, 0.5); my @out = (0) x 7; my @history = (0, 0);
    my $n = direct_fir(\@x, \@k, \@out, \@history);
    show($n, \@out);

=back

=head2 direct_fir_f32

Single precision form of L</direct_fir>. Use the same inputs, limits, return type and errors.
Replace C<direct_fir> with C<direct_fir_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 wiener_deconvolve

=over 4

=item wiener_deconvolve(\@y, \@k, $snr, \@out, \@scratch)

Estimates a record before a known filter changed it. Use it when you know one noise level for the whole
repeating record. Writes and returns C<scalar @y> estimated samples in C<U>; the model joins the end to the
start.

C<y>: length is a nonzero power of two; sample values are not restricted. C<k>: between 1 and C<scalar @y>
elements; sample values are not restricted. C<snr>: no unit; finite and greater than zero. C<out>: at least
C<scalar @y> samples. C<scratch>: at least C<wiener_scratch_len(scalar @y)>. Domain and buffer violations throw
C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(wiener_deconvolve wiener_scratch_len);
    my @y = (1, 2, 3, 4); my @k = (1, 0.5, 0, 0); my @out = (0) x 4;
    my @scratch = (0) x wiener_scratch_len(4);
    my $n = wiener_deconvolve(\@y, \@k, 100, \@out, \@scratch);
    show($n, \@out);

=back

=head2 wiener_deconvolve_f32

Single precision form of L</wiener_deconvolve>. Use the same inputs, limits, return type and errors.
Replace C<wiener_deconvolve> with C<wiener_deconvolve_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 wiener_deconvolve_nsr

=over 4

=item wiener_deconvolve_nsr(\@y, \@k, \@nsr, \@out, \@scratch)

Estimates a record before filtering with a different noise level for each frequency. Use it when some frequency
ranges are noisier than others. Writes and returns C<scalar @y> estimated samples in C<U>; the model joins the
end to the start.

C<y>: length is a nonzero power of two; sample values are not restricted. C<k>: between 1 and C<scalar @y>
elements; sample values are not restricted. C<nsr>: no unit; exactly C<scalar @y> finite positive values in FFT
bin order. C<out>: at least C<scalar @y> samples. C<scratch>: at least C<wiener_scratch_len(scalar @y)>. Domain
and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(wiener_deconvolve_nsr wiener_scratch_len);
    my @y = (1, 2, 3, 4); my @k = (1, 0.5, 0, 0); my @out = (0) x 4;
    my @scratch = (0) x wiener_scratch_len(4); my @nsr = (0.01, 0.01, 0.01, 0.01);
    my $n = wiener_deconvolve_nsr(\@y, \@k, \@nsr, \@out, \@scratch);
    show($n, \@out);

=back

=head2 wiener_deconvolve_nsr_f32

Single precision form of L</wiener_deconvolve_nsr>. Use the same inputs, limits, return type and errors.
Replace C<wiener_deconvolve_nsr> with C<wiener_deconvolve_nsr_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 tikhonov_gcv

=over 4

=item tikhonov_gcv(\@y, \@k, $lambda, \@scratch)

Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing
a strength. Returns one GCV score in squared observation units (C<U²>); smaller scores indicate a better setting
by this rule.

C<y>: length is a nonzero power of two; sample values are not restricted. C<k>: between 1 and C<scalar @y>
elements; sample values are not restricted. C<lambda>: no unit; finite and greater than zero. C<scratch>: at
least C<wiener_scratch_len(scalar @y)>. Domain and buffer violations throw C<InvalidInput>. Length overflow
throws C<NoValue>.

    use Math::RiceMath::Conv qw(tikhonov_gcv wiener_scratch_len);
    my @y = (1, 2, 3, 4); my @k = (1, 0.5, 0, 0); my @scratch = (0) x wiener_scratch_len(4);
    printf "%.6g\n", tikhonov_gcv(\@y, \@k, 0.1, \@scratch);

=back

=head2 tikhonov_gcv_f32

Single precision form of L</tikhonov_gcv>. Use the same inputs, limits, return type and errors.
Replace C<tikhonov_gcv> with C<tikhonov_gcv_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 richardson_lucy

=over 4

=item richardson_lucy(\@y, \@k, $iterations, \@out, \@scratch)

Estimates a nonnegative record before a known filter spread it out. Use it when negative measurements have no
meaning and you want repeated corrections. Writes and returns C<scalar @y> estimated samples in C<U> for a
circular filter model.

C<y>: nonempty, finite, and nonnegative. C<k>: nonempty, finite, nonnegative, no longer than C<y>, and with sum
greater than zero. C<iterations>: at least 1; no unit. C<out>: at least C<scalar @y> samples. C<scratch>: at
least C<2 * scalar @y> samples. Domain and buffer violations throw C<InvalidInput>. Length overflow throws
C<NoValue>.

    use Math::RiceMath::Conv qw(richardson_lucy);
    my @y = (1, 2, 3, 2, 1); my @k = (0.25, 0.5, 0.25); my @out = (0) x 5; my @scratch = (0) x 15;
    my $n = richardson_lucy(\@y, \@k, 5, \@out, \@scratch);
    show($n, \@out);

=back

=head2 richardson_lucy_f32

Single precision form of L</richardson_lucy>. Use the same inputs, limits, return type and errors.
Replace C<richardson_lucy> with C<richardson_lucy_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 method_cost

=over 4

=item method_cost($method, $nx, $nk, $complex)

Estimates how much arithmetic a filter method will need. Use it to compare methods before you reserve work
space. Returns an estimated real-operation count, capped at C<size_t maximum>; it is not a time in seconds.

C<method>: no unit. C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. C<complex>: no unit. Domain
and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(method_cost);
    say method_cost(0, 3, 3, 0);

=back

=head2 method_cost_f32

Single precision form of L</method_cost>. Use the same inputs, limits, return type and errors.
Replace C<method_cost> with C<method_cost_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 choose_method

=over 4

=item choose_method($nx, $nk, $complex, $finite)

Suggests a filter method from the record and filter sizes. Use it when you want a repeatable choice without
timing runs. Returns integer code C<0> (direct), C<1> (FFT), or C<2> (overlap-add); ties prefer them in that
order. A false C<finite> selects C<0>.

C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. C<complex>: no unit. C<finite>: no unit. Domain
and buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(choose_method);
    say choose_method(3, 3, 0, 1);

=back

=head2 choose_method_f32

Single precision form of L</choose_method>. Use the same inputs, limits, return type and errors.
Replace C<choose_method> with C<choose_method_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 output_len

=over 4

=item output_len($nx, $nk, $mode)

Tells you how much output space your chosen part of the result needs. Call it before you make the output buffer.
Returns a sample count: C<nx + nk - 1> for Full, C<nx> for Same, or C<nx - nk + 1> for Valid.

C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. C<mode>: C<Valid> requires C<nk <= nx>. Domain and
buffer violations throw C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(output_len);
    say output_len(3, 3, 0);

=back

=head2 output_len_f32

Single precision form of L</output_len>. Use the same inputs, limits, return type and errors.
Replace C<output_len> with C<output_len_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 fft_len

=over 4

=item fft_len($nx, $nk)

Tells you how long a transform must be to filter the whole record. Use it to understand the transform size
before processing. Returns the smallest power of two at least C<nx + nk - 1>, in samples.

C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. Domain and buffer violations throw
C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(fft_len);
    say fft_len(3, 3);

=back

=head2 fft_len_f32

Single precision form of L</fft_len>. Use the same inputs, limits, return type and errors.
Replace C<fft_len> with C<fft_len_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 fft_scratch_len

=over 4

=item fft_scratch_len($nx, $nk)

Tells you how much work space a whole-record transform needs. Use it before FFT or automatic filtering. Returns
C<2 * L + L / 2> complex elements, where C<L = fft_len(nx, nk)>.

C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. Domain and buffer violations throw
C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(fft_scratch_len fft_scratch_len);
    say fft_scratch_len(3, 3);

=back

=head2 fft_scratch_len_f32

Single precision form of L</fft_scratch_len>. Use the same inputs, limits, return type and errors.
Replace C<fft_scratch_len> with C<fft_scratch_len_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 oa_block_len

=over 4

=item oa_block_len($nx, $nk)

Tells you the transform size for filtering in smaller pieces. Use it when you need to plan overlap-add work.
Returns an FFT length C<N> in samples. It is the smaller of C<fft_len(nx, nk)> and the next power of two at
least C<8 * nk>; if the latter cannot fit, it uses the full FFT length. Each block holds C<N - nk + 1> input
samples.

C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. Domain and buffer violations throw
C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(oa_block_len);
    say oa_block_len(3, 3);

=back

=head2 oa_block_len_f32

Single precision form of L</oa_block_len>. Use the same inputs, limits, return type and errors.
Replace C<oa_block_len> with C<oa_block_len_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 oa_scratch_len

=over 4

=item oa_scratch_len($nx, $nk)

Tells you how much work space piece-by-piece filtering needs. Call it before overlap-add filtering. Returns C<2
* N + N / 2> complex elements, where C<N = oa_block_len(nx, nk)>.

C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. Domain and buffer violations throw
C<InvalidInput>. Length overflow throws C<NoValue>.

    use Math::RiceMath::Conv qw(oa_scratch_len oa_scratch_len);
    say oa_scratch_len(3, 3);

=back

=head2 oa_scratch_len_f32

Single precision form of L</oa_scratch_len>. Use the same inputs, limits, return type and errors.
Replace C<oa_scratch_len> with C<oa_scratch_len_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 stream_scratch_len

=over 4

=item stream_scratch_len($nk, $block)

Tells you how much work space a stream filter needs. Use it when you choose the largest input group you will
send. Returns C<2 * N + N / 2> complex elements, where C<N> is the smallest power of two at least C<block + nk -
1>.

C<nk>: at least 1. C<block>: at least 1. Domain and buffer violations throw C<InvalidInput>. Length overflow
throws C<NoValue>.

    use Math::RiceMath::Conv qw(stream_scratch_len stream_scratch_len);
    say stream_scratch_len(3, 4);

=back

=head2 stream_scratch_len_f32

Single precision form of L</stream_scratch_len>. Use the same inputs, limits, return type and errors.
Replace C<stream_scratch_len> with C<stream_scratch_len_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head2 wiener_scratch_len

=over 4

=item wiener_scratch_len($ny)

Tells you how much work space transform-based signal recovery needs. Call it before you reserve the recovery
buffer. Returns C<2 * ny + ny / 2> complex elements.

C<ny>: a nonzero power of two. Domain and buffer violations throw C<InvalidInput>. Length overflow throws
C<NoValue>.

    use Math::RiceMath::Conv qw(wiener_scratch_len wiener_scratch_len);
    say wiener_scratch_len(4);

=back

=head2 wiener_scratch_len_f32

Single precision form of L</wiener_scratch_len>. Use the same inputs, limits, return type and errors.
Replace C<wiener_scratch_len> with C<wiener_scratch_len_f32> in the example and its import list.
Samples and real results use C<float> instead of C<double>.

=head1 ERRORS

Catch an exception with C<eval>.
Test C<ref $@> and C<< $@->isa('Math::RiceMath::Conv::Error') >>.
Each class below inherits from L<Math::RiceMath::Conv::Error>:

=over 4

=item Math::RiceMath::Conv::Error::InvalidInput

An argument violates a function's domain, mode rule or buffer length.
The C error kind is C<1> (C<invalid_input>).

=item Math::RiceMath::Conv::Error::NoValue

A required length cannot fit in C<size_t>.
The C error kind is C<2> (C<no_value>).

=item Math::RiceMath::Conv::Error::NullPointer

A required C pointer is null. The C error kind is C<3> (C<null_pointer>).
The Perl binding normally supplies the pointers itself.

=item Math::RiceMath::Conv::Error::Panic

The Rust call panicked. The C error kind is C<4> (C<panic>).

=item Math::RiceMath::Conv::Error::UnknownError

The C library reports an unknown error. The kind is C<5> (C<unknown_error>).

=item Math::RiceMath::Conv::Error::LibraryNotFound

The loader cannot find the shared library.
An explicit C<RICEMATH_CONV_LIB> path must name an existing file.
This error has a message, without C status or detail fields.

=back

The C error objects provide C<status> (the full C code), C<kind> (the low byte),
C<kind_name>, C<field> (argument name), and C<reason> (the C explanation).
C<position> is the zero-based C argument position when the code includes one.
It can differ from the Perl argument position.
C<expected>, C<found> and C<index> hold integer detail values when present.
C<expected_value> and C<found_value> hold real detail values when present.
Absent numeric details are C<undef>.
C<message> returns readable text. String use calls C<message>.
C<throw(%fields)> constructs and throws an error object.
A wrong argument count uses plain C<croak> text.
A C<shape> array without exactly two elements also uses plain C<croak> text.
FFI loading and conversion failures can also raise Perl errors.

=head1 NUMBER TYPES AND ACCURACY

Inputs are Perl numbers. Samples and real parameters pass as C<double>.
Names ending in C<_f32> pass them as C<float>.
Lengths, modes, methods, flags, block sizes and iteration counts are whole numbers.
Lengths use native C<size_t>; mode, method and flag codes use signed 32-bit integers.
The binding does not supply an exact integer convolution or a complex sample type.
Numeric strings use Perl and FFI numeric conversion.
They do not request exact decimal or arbitrary precision arithmetic.
Floating conversion can round a value before the core sees it.
Use whole numbers that fit the native integer type for lengths and counts.

Length and method answers are checked for exact equality.
Sample results are checked against high-precision and independent reference values.
The Rust validation covers 3395 cases, including expected errors.
The largest observed error is C<4.050e+00> for C<convolve_auto> with C<f32>.
Its unit is C<eps * scale + tiny>, not a percentage.
Every reference case meets its stated tolerance.
These observations are not a bound for every possible input.
For the same converted inputs, the binding returns the Rust core's result bits.
See L<https://github.com/ricemath/ricemath-conv/blob/HEAD/docs/perl.md> for accuracy details.

=head1 SEE ALSO

L<Math::RiceMath::Conv::Error>, L<Math::RiceMath::Conv::FFI>, L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-conv/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report faults at L<https://github.com/ricemath/ricemath-conv/issues>.
Read the module reference at L<https://metacpan.org/pod/Math::RiceMath::Conv>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice.
Licensed under MIT OR Apache-2.0, at your option.
See the LICENSE file in this distribution.
The author's home page is L<https://justanyone.com>.

=cut
