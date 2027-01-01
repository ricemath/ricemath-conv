package Math::RiceMath::Conv;

use 5.020;
use strict;
use warnings;
use Carp                        qw(croak);
use Exporter                    qw(import);
use Symbol                      qw(qualify_to_ref);
use Math::RiceMath::Conv::Error ();
use Math::RiceMath::Conv::FFI   ();

our $VERSION   = 'v0.1.2';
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
    [ 'u_work_len',              [qw(nx nk mode)] ],
    [ 'convolve_u',              [qw(x k std_dev std_dev_k mode out_std work out)] ],
    [ 'correlate_u',             [qw(x k std_dev std_dev_k mode out_std work out)] ],
    [ 'fftconvolve_u',           [qw(x k std_dev std_dev_k mode out_std work scratch out)] ],
    [ 'fftcorrelate_u',          [qw(x k std_dev std_dev_k mode out_std work scratch out)] ],
    [ 'oaconvolve_u',            [qw(x k std_dev std_dev_k mode out_std work scratch out)] ],
    [ 'oacorrelate_u',           [qw(x k std_dev std_dev_k mode out_std work scratch out)] ],
    [ 'circular_convolve_u',     [qw(x k std_dev std_dev_k out_std work out)] ],
    [ 'circular_correlate_u',    [qw(x k std_dev std_dev_k out_std work out)] ],
    [ 'wiener_deconvolve_u',     [qw(y k snr std_dev out_std work scratch out)] ],
    [ 'wiener_deconvolve_nsr_u', [qw(y k nsr std_dev out_std work scratch out)] ],
    [ 'tikhonov_lcurve_u',       [qw(y k std_dev out_std work scratch out)] ],
    [ 'tikhonov_lcurve',         [qw(y k scratch out)] ],
    [ 'tikhonov_gcv_u',          [qw(y k lambda std_dev work scratch)] ],
    [ 'output_len_3d',           [qw(shape k_shape mode)] ],
    [ 'u3_work_len',             [qw(shape k_shape mode)] ],
    [ 'circular_convolve_3d',    [qw(x shape k k_shape out)] ],
    [ 'convolve_3d',             [qw(x shape k k_shape mode out)] ],
    [ 'convolve_3d_u',           [qw(x shape k k_shape std_dev std_dev_k mode out_std work out)] ],
    [ 'exact_scratch_len',       [qw(nx nk)] ],
);
my %ARRAY = map { $_ => 1 }
    qw(x y k nsr out scratch history lens shape k_shape lane std_dev std_dev_k out_std work);
my %INPUT = map { $_ => 1 } qw(x y k nsr history lens shape k_shape std_dev std_dev_k);
my %SIZE  = ( f64 => [ 'd', 8 ], f32 => [ 'f', 4 ] );
my %BITS  = ( expected => 1, found => 2, index => 4, expected_value => 8, found_value => 16 );

sub _buffer {
    my ( $name, $value, $type, $keep, $config ) = @_;
    my $real_scratch = $config->{real_scratch};
    my $dimensions   = $config->{dimensions};
    my ( $fmt, $size ) = @{ $SIZE{$type} };
    ( $fmt, $size ) = ( 'J', length pack 'J', 0 ) if $name =~ /\A(?:lens|shape|k_shape)\z/x;
    my $count = scalar @{$value};
    croak(
        $dimensions == 3
        ? 'shape must contain three dimensions'
        : 'shape must contain two dimensions'
    ) if $name =~ /\A(?:shape|k_shape)\z/x && $count != $dimensions;
    my $cells = $name eq 'scratch' && !$real_scratch ? 2 * $count : $count;
    $keep->{$name} = (
        $INPUT{$name}
        ? pack( "${fmt}*", @{$value} )
        : "\0" x ( $cells * $size )
    ) . ( "\0" x 16 );
    require FFI::Platypus::Buffer;
    my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer( $keep->{$name} );
    return $name =~ /\A(?:shape|k_shape)\z/x ? ($pointer) : ( $pointer, $count );
}

sub _types {
    my ( $name, $real ) = @_;
    return ('opaque')             if $name =~ /\A(?:shape|k_shape)\z/x;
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
    my %result = (
        choose_method     => 'sint32*',
        tikhonov_gcv      => "$real*",
        tikhonov_gcv_u    => "$real*",
        tikhonov_lcurve   => "$real*",
        tikhonov_lcurve_u => "$real*"
    );
    my $result = $result{$name} // 'size_t*';
    my $call;
    return sub {
        return _with_uncertainty( $name, $names, $type, @_ )   if @_ == @{$names} + 1;
        croak "$name takes " . scalar @{$names} . ' arguments' if @_ != @{$names};
        my %arg;
        @arg{ @{$names} } = @_;
        $call //= Math::RiceMath::Conv::FFI::function( $c_name,
            [ @types, $result, ( $name eq 'tikhonov_gcv_u' ? ("$real*") : () ), 'detail_t' ] );
        my ( %keep, $written, $score_std );
        my @call = map {
            $ARRAY{$_}
                ? _buffer(
                $_,
                $arg{$_},
                $type,
                \%keep,
                {   real_scratch => $name eq 'richardson_lucy',
                    dimensions   => ( $name =~ /_3d/x || $name eq 'u3_work_len' ? 3 : 2 )
                }
                )
                : $arg{$_}
        } @{$order};
        my $detail = Math::RiceMath::Conv::FFI::Detail->new;
        my $code
            = $call->call( @call, \$written, ( $name eq 'tikhonov_gcv_u' ? ( \$score_std ) : () ),
            $detail );
        _throw( $detail, $code ) if $code != 0;
        @{ $arg{out_std} } = unpack "$SIZE{$type}[0]" . scalar( @{ $arg{out_std} } ), $keep{out_std}
            if $arg{out_std};
        @{ $arg{out} }
            = unpack "$SIZE{$type}[0]"
            . ( $name =~ /lcurve/ ? scalar( @{ $arg{out} } ) : $written ), $keep{out}
            if $arg{out};
        if ( $arg{history} ) {
            my $n = scalar @{ $arg{history} };
            @{ $arg{history} } = unpack "$SIZE{$type}[0]$n", $keep{history};
        }
        return [ $written, $score_std ] if $name eq 'tikhonov_gcv_u';
        return $written;
    };
}
for my $row (@TABLE) {
    my ( $name, $names, $order ) = @{$row};
    for my $type (qw(f64 f32)) {
        next if $name eq 'exact_scratch_len' && $type eq 'f32';
        my $public = $name . ( $type eq 'f32' ? '_f32' : q{} );
        *{ qualify_to_ref( $public, __PACKAGE__ ) }
            = _make( $name, $names, $order // $names, $type );
        push @EXPORT_OK, $public;
    }
}

# Resampling and smoothing. Tokens: kind:name. s size_t, i int32, d real, in/out real list, work
# double list, shape size_t list of fixed length, fix real list of fixed length.
my @RESAMPLE = (

    # BEGIN GENERATED RESAMPLE TABLE
    [ 'upfirdn_len',            [qw(s:nx s:nh s:up s:down)] ],
    [ 'resample_poly_len',      [qw(s:nx s:up s:down)] ],
    [ 'kaiser_filter_len',      [qw(s:up s:down s:half_width)] ],
    [ 'upfirdn',                [qw(in:x in:h s:up s:down out:out)] ],
    [ 'upfirdn_u',              [qw(in:x in:h s:up s:down in:std_dev out:out out:out_std)] ],
    [ 'kaiser_lowpass',         [qw(s:up s:down s:half_width d:beta out:h)] ],
    [ 'resample_poly',          [qw(in:x s:up s:down in:h out:out)] ],
    [ 'resample_poly_u',        [qw(in:x s:up s:down in:h in:std_dev out:out out:out_std)] ],
    [ 'resample_poly_kaiser',   [qw(in:x s:up s:down s:half_width d:beta out:out out:filter)] ],
    [ 'resample_fourier',       [qw(in:x out:out)] ],
    [ 'resample_fourier_u',     [qw(in:x in:std_dev out:out out:out_std)] ],
    [ 'savgol_coeffs_work_len', [qw(s:window s:degree)] ],
    [ 'savgol_filter_work_len', [qw(s:window s:degree)] ],
    [ 'gaussian_kernel_len',    [qw(d:sigma d:truncate)] ],
    [ 'savgol_coeffs',          [qw(s:window s:degree s:deriv d:delta out:coeffs work:work)] ],
    [   'savgol_filter',
        [qw(in:x s:window s:degree s:deriv d:delta i:edge d:cval out:out work:work)]
    ],
    [   'savgol_filter_u',
        [   qw(in:x s:window s:degree s:deriv d:delta i:edge d:cval in:std_dev out:out out:out_std work:work)
        ]
    ],
    [ 'gaussian_kernel', [qw(d:sigma s:order d:truncate out:kernel)] ],
    [   'gaussian_filter_1d', [qw(in:x d:sigma s:order d:truncate i:edge d:cval out:kernel out:out)]
    ],
    [   'gaussian_filter_1d_u',
        [   qw(in:x d:sigma s:order d:truncate i:edge d:cval in:std_dev out:kernel out:out out:out_std)
        ]
    ],
    [   'gaussian_filter_2d',
        [   qw(in:x shape:shape fix:sigma shape:order d:truncate i:edge d:cval out:kernel out:work out:out)
        ]
    ],
    [   'gaussian_filter_3d',
        [   qw(in:x shape:shape fix:sigma shape:order d:truncate i:edge d:cval out:kernel out:work out:out)
        ]
    ],
    [ 'baseline_asls_work_len', [qw(s:n)] ],
    [ 'baseline_two_ranges',    [qw(in:x in:y fix:left fix:right out:baseline out:corrected)] ],
    [ 'baseline_polynomial',    [qw(in:x in:y s:degree s:clips out:baseline out:corrected)] ],
    [   'baseline_asls',
        [qw(in:y d:lambda d:p s:max_iter d:tol out:baseline out:corrected work:work)]
    ],
    [ 'baseline_blank', [qw(in:y in:blank d:scale out:baseline out:corrected)] ],
    [   'baseline_blank_u',
        [qw(in:y in:blank d:scale in:std_y in:std_blank out:baseline out:corrected out:out_std)]
    ],
    [ 'find_peaks_work_len',  [qw(s:n)] ],
    [ 'find_peaks',           [qw(in:x in:y fix:limits peaks:peaks swork:work)] ],
    [ 'peak_area',            [qw(in:x in:y d:lo d:hi val:value)] ],
    [ 'peak_area_baseline',   [qw(in:x in:y d:lo d:hi val:value)] ],
    [ 'peak_area_u',          [qw(in:x in:y in:std_y d:lo d:hi val:value val:out_std)] ],
    [ 'peak_area_basel
KIT NOTE, NOT FILE CONTENT: this output was shortened by the kit; the file on disk is whole; show a part with sed -n A,Bp FILE (kit removed 85699 bytes)
