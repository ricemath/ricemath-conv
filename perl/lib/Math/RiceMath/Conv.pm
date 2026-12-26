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
    [ 'peak_area_baseline_u', [qw(in:x in:y in:std_y d:lo d:hi val:value val:out_std)] ],
    [ 'peak_resolution',      [qw(peak:a peak:b val:value)] ],
    [   'peak_resolution_u',
        [qw(peak:a peak:b fix:std_position fix:std_width val:value val:out_std)]
    ],
    [ 'noise_std',  [qw(in:y val:value)] ],
    [ 'peak_snr',   [qw(peak:peak d:noise val:value)] ],
    [ 'peak_snr_u', [qw(peak:peak d:noise d:std_prominence d:std_noise val:value val:out_std)] ],

    # END GENERATED RESAMPLE TABLE
);
my %TRIM = map { $_ => 1 } qw(out out_std coeffs h);

# A peak is a list of ten numbers: index, position, height, fit_height, prominence, left_base,
# right_base, width, left_x, right_x. The C record has padding after the last f32 member.
my %PEAK_PACK = ( f64 => 'JddddJJddd', f32 => 'JffffJJfffx4' );

sub _rs_types {
    my ( $tokens, $real ) = @_;
    my %by = (
        s     => ['size_t'],
        i     => ['sint32'],
        d     => [$real],
        in    => [ 'opaque', 'size_t' ],
        out   => [ 'opaque', 'size_t' ],
        work  => [ 'opaque', 'size_t' ],
        swork => [ 'opaque', 'size_t' ],
        peaks => [ 'opaque', 'size_t' ],
        peak  => ['opaque'],
        val   => ["$real*"],
        shape => ['opaque'],
        fix   => ['opaque'],
    );
    return map { @{ $by{ ( split /:/x, $_ )[0] } } } @{$tokens};
}

sub _rs_buffer {
    my ( $kind, $name, $value, $context ) = @_;
    my ( $type, $dims, $keep ) = @{$context}{qw(type dims keep)};
    croak "$name must be an array reference" if ref $value ne 'ARRAY';
    my ( $fmt, $size ) = @{ $SIZE{$type} };
    ( $fmt, $size ) = ( 'd', 8 ) if $kind eq 'work';
    ( $fmt, $size ) = ( 'J', length pack 'J', 0 ) if $kind =~ /\A(?:shape|swork)\z/x;
    my $count = scalar @{$value};
    croak "$name must contain $dims values" if $kind =~ /\A(?:shape|fix)\z/x && $count != $dims;
    croak "$name must contain 10 values"    if $kind eq 'peak'               && $count != 10;
    my $raw
        = $kind eq 'peak'                  ? pack( $PEAK_PACK{$type}, @{$value} )
        : $kind =~ /\A(?:in|shape|fix)\z/x ? pack( "${fmt}*", @{$value} )
        : $kind eq 'peaks'                 ? "\0" x ( $count * length pack $PEAK_PACK{$type} )
        :                                    "\0" x ( $count * $size );
    $keep->{$name} = $raw . ( "\0" x 16 );
    require FFI::Platypus::Buffer;
    my ($pointer) = FFI::Platypus::Buffer::scalar_to_buffer( $keep->{$name} );
    return $kind =~ /\A(?:shape|fix|peak)\z/x ? ($pointer) : ( $pointer, $count );
}

sub _rs_copy_back {
    my ( $copy, $keep, $context ) = @_;
    my ( $type, $name, $written ) = @{$context}{qw(type name written)};
    for my $row ( @{$copy} ) {
        my ( $kind, $arg, $list ) = @{$row};
        if ( $kind eq 'peaks' ) {
            my $stride = length pack $PEAK_PACK{$type}, (0) x 10;
            @{$list}
                = map { [ unpack $PEAK_PACK{$type}, substr $keep->{$arg}, $_ * $stride, $stride ] }
                0 .. $written - 1;
            next;
        }
        my $count
            = $TRIM{$arg} || ( $arg eq 'kernel' && $name =~ /\Agaussian_kernel/x )
            ? $written
            : scalar @{$list};
        @{$list} = unpack "$SIZE{$type}[0]$count", $keep->{$arg};
    }
    return 1;
}

sub _make_resample {
    my ( $name, $tokens, $type ) = @_;
    my $c_name = "rm_conv_$name" . ( $type eq 'f32' ? '_f32' : q{} );
    my $real   = $type eq 'f32'    ? 'float' : 'double';
    my $dims   = $name =~ /_3d\z/x ? 3 : $name eq 'find_peaks' ? 5 : 2;
    my $values = grep {/\Aval:/x} @{$tokens};
    my @types  = ( _rs_types( $tokens, $real ), ( $values ? () : 'size_t*' ), 'detail_t' );
    my $given  = grep { !/\Aval:/x } @{$tokens};
    my $call;
    return sub {
        croak "$name takes $given arguments" if @_ != $given;
        $call //= Math::RiceMath::Conv::FFI::function( $c_name, \@types );
        my ( %keep, @call, @copy, @results );
        my $next = 0;
        for my $token ( @{$tokens} ) {
            my ( $kind, $arg ) = split /:/x, $token;
            if ( $kind eq 'val' ) {
                my $slot = scalar @results;
                $results[$slot] = 0;
                push @call, \$results[$slot];
                next;
            }
            my $value = $_[ $next++ ];
            if ( $kind =~ /\A(?:s|i|d)\z/x ) { push @call, $value; next; }
            push @call,
                _rs_buffer( $kind, $arg, $value, { type => $type, dims => $dims, keep => \%keep } );
            push @copy, [ $kind, $arg, $value ]
                if $kind =~ /\A(?:out|peaks)\z/x || $arg =~ /\A(?:filter|kernel)\z/x;
        }
        my $detail = Math::RiceMath::Conv::FFI::Detail->new;
        my $written;
        my $code = $call->call( @call, ( $values ? () : \$written ), $detail );
        _throw( $detail, $code ) if $code != 0;
        _rs_copy_back( \@copy, \%keep, { type => $type, name => $name, written => $written } );
        return $values > 1 ? [@results] : $values ? $results[0] : $written;
    };
}
for my $row (@RESAMPLE) {
    my ( $name, $tokens ) = @{$row};
    for my $type (qw(f64 f32)) {
        my $public = $name . ( $type eq 'f32' ? '_f32' : q{} );
        *{ qualify_to_ref( $public, __PACKAGE__ ) } = _make_resample( $name, $tokens, $type );
        push @EXPORT_OK, $public;
    }
}

sub error_kind {
    my ($code) = @_;
    return Math::RiceMath::Conv::FFI::function( 'rm_conv_error_kind', ['sint32'] )->call($code);
}

sub error_kind_name {
    my ($code) = @_;
    return Math::RiceMath::Conv::FFI::function( 'rm_conv_error_kind_name', ['sint32'], 'string' )
        ->call($code);
}

sub version {
    return Math::RiceMath::Conv::FFI::function( 'rm_conv_version', [], 'string' )->call();
}

sub convolve_exact {
    my ( $x, $k, $scratch, $lo, $hi ) = @_;
    require FFI::Platypus::Buffer;
    my @packed = (
        pack( 'q*', @{$x} ),
        pack( 'q*', @{$k} ),
        "\0" x ( 8 * @{$scratch} + 8 ),
        "\0" x ( 8 * @{$lo} + 8 ),
        "\0" x ( 8 * @{$hi} + 8 )
    );
    my @ptr = map { scalar( ( FFI::Platypus::Buffer::scalar_to_buffer($_) )[0] ) } @packed;
    my $f   = Math::RiceMath::Conv::FFI::function( 'rm_conv_convolve_exact',
        [qw(opaque size_t opaque size_t opaque size_t opaque opaque size_t size_t* detail_t)] );
    croak 'out_hi is shorter than out_lo' if @{$hi} < @{$lo};
    my $n;
    my $d    = Math::RiceMath::Conv::FFI::Detail->new;
    my $code = $f->call(
        $ptr[0],       scalar @{$x},       $ptr[1], scalar @{$k},
        $ptr[2],       scalar @{$scratch}, $ptr[3], $ptr[4],
        scalar @{$lo}, \$n,                $d
    );
    _throw( $d, $code ) if $code;
    @{$lo} = unpack "Q$n", $packed[3];
    @{$hi} = unpack "q$n", $packed[4];
    return $n;
}
push @EXPORT_OK, qw(error_kind error_kind_name version convolve_exact);

sub _with_uncertainty {
    my ( $name, $names, $type, @values ) = @_;
    my $options = pop @values;
    croak 'expected final options hash with std_dev' if ref($options) ne 'HASH';
    my %arg;
    @arg{ @{$names} } = @values;
    croak 'std_dev is required' if !exists $options->{std_dev};
    $arg{std_dev} = ref( $options->{std_dev} ) ? $options->{std_dev} : [ $options->{std_dev} ];
    my $sk = $options->{std_dev_k} // 0;
    $arg{std_dev_k} = ref($sk) ? $sk : [$sk];
    my $n = $arg{out} ? scalar @{ $arg{out} } : 1;
    $arg{out_std} = [ (0) x $n ];
    my $nx = scalar @{ $arg{x} // $arg{y} };
    $arg{work} = [ (0) x ( 4 * $nx + 4 * @{ $arg{k} } + 2 * $n + 16 ) ];
    my ($row) = grep { $_->[0] eq $name . '_u' } @TABLE;
    croak 'std_dev is unavailable for this function' if !$row;
    my $u      = __PACKAGE__->can( $name . '_u' . ( $type eq 'f32' ? '_f32' : q{} ) );
    my $result = $u->( @arg{ @{ $row->[1] } } );
    return {
        value   => $arg{out} // $result->[0],
        std_dev => $name eq 'tikhonov_gcv' ? $result->[1] : $arg{out_std},
        result  => $result
    };
}

1;

__END__

=encoding UTF-8

=head1 NAME

Math::RiceMath::Conv - Discrete convolution, correlation and signal recovery

=head1 VERSION

Version v0.1.2.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::Conv qw(output_len convolve correlate);

    my @x = (1, 2, 3); my @k = (0, 1, 0.5);
    my @out = (0) x output_len(scalar @x, scalar @k, 0);
    my $n = convolve(\@x, \@k, 0, \@out);
    print "convolve ($n): @out\n";
    $n = correlate(\@x, \@k, 0, \@out);
    print "correlate ($n): @out\n";

This prints C<convolve (5): 0 1 2.5 4 1.5> and C<correlate (5): 0.5 2 3.5 3 0> on separate lines.

=head1 DESCRIPTION

This module filters lists of real measurements with discrete convolution. It finds pattern matches with correlation. It estimates signals before filtering with regularized deconvolution. It supports repeating signals, grids, batches and one-shot stream filters. The functions call the verified Rust core through the C shared library C<ricemath-conv-capi> via L<FFI::Platypus>. Get prebuilt libraries from L<https://github.com/ricemath/ricemath-conv/releases>. Set C<RICEMATH_CONV_LIB> to select a library file.

=head1 INSTALLATION

Use Perl 5.20 or newer and FFI::Platypus 2.00 or newer. Install a prebuilt C<ricemath-conv-capi> shared library from L<https://github.com/ricemath/ricemath-conv/releases>. Make it available to the system library loader. Alternatively, set C<RICEMATH_CONV_LIB> to its file path. Then install the Perl module:

    cpanm Math::RiceMath::Conv

=head1 EXPORTS

Nothing is exported by default. Select names from C<@Math::RiceMath::Conv::EXPORT_OK>, for example C<use Math::RiceMath::Conv qw(convolve output_len)>; see the SYNOPSIS.

=head1 FUNCTIONS

=over 4

=item output_len(nx, nk, mode), fft_len(nx, nk), fft_scratch_len(nx, nk), oa_block_len(nx, nk), oa_scratch_len(nx, nk), stream_scratch_len(nk, block), wiener_scratch_len(ny), circular_convolve(x, k, out), circular_correlate(x, k, out), circular_convolve_2d(x, rows, k, k_rows, out), circular_correlate_2d(x, rows, k, k_rows, out), convolve(x, k, mode, out), correlate(x, k, mode, out), fftconvolve(x, k, mode, out, scratch), fftcorrelate(x, k, mode, out, scratch), method_cost(method, nx, nk, complex), choose_method(nx, nk, complex, finite), oaconvolve(x, k, mode, out, scratch), oacorrelate(x, k, mode, out, scratch), convolve_auto(x, k, mode, out, scratch), correlate_auto(x, k, mode, out, scratch), convolve_batch(x, lens, k, mode, out, scratch), correlate_batch(x, lens, k, mode, out, scratch), convolve_axis(x, shape, axis, k, mode, out, scratch, lane), correlate_axis(x, shape, axis, k, mode, out, scratch, lane), overlap_save(x, k, block, out, scratch, history), direct_fir(x, k, out, history), wiener_deconvolve(y, k, snr, out, scratch), wiener_deconvolve_nsr(y, k, nsr, out, scratch), tikhonov_gcv(y, k, lambda, scratch), richardson_lucy(y, k, iterations, out, scratch)

Call forms use Perl argument order. Domains and examples follow.

=item upfirdn_len($nx, $nh, $up, $down), upfirdn(\@x, \@h, $up, $down, \@out), upfirdn_u(\@x, \@h, $up, $down, \@std_dev, \@out, \@out_std), resample_poly_len($nx, $up, $down), kaiser_filter_len($up, $down, $half_width), kaiser_lowpass($up, $down, $half_width, $beta, \@h), resample_poly(\@x, $up, $down, \@h, \@out), resample_poly_u(\@x, $up, $down, \@h, \@std_dev, \@out, \@out_std), resample_poly_kaiser(\@x, $up, $down, $half_width, $beta, \@out, \@filter), resample_fourier(\@x, \@out), resample_fourier_u(\@x, \@std_dev, \@out, \@out_std), savgol_coeffs_work_len($window, $degree), savgol_filter_work_len($window, $degree), savgol_coeffs($window, $degree, $deriv, $delta, \@coeffs, \@work), savgol_filter(\@x, $window, $degree, $deriv, $delta, $edge, $cval, \@out, \@work), savgol_filter_u(\@x, $window, $degree, $deriv, $delta, $edge, $cval, \@std_dev, \@out, \@out_std, \@work), gaussian_kernel_len($sigma, $truncate), gaussian_kernel($sigma, $order, $truncate, \@kernel), gaussian_filter_1d(\@x, $sigma, $order, $truncate, $edge, $cval, \@kernel, \@out), gaussian_filter_1d_u(\@x, $sigma, $order, $truncate, $edge, $cval, \@std_dev, \@kernel, \@out, \@out_std), gaussian_filter_2d(\@x, \@shape, \@sigma, \@order, $truncate, $edge, $cval, \@kernel, \@work, \@out), gaussian_filter_3d(\@x, \@shape, \@sigma, \@order, $truncate, $edge, $cval, \@kernel, \@work, \@out), baseline_asls_work_len($n), baseline_two_ranges(\@x, \@y, \@left, \@right, \@baseline, \@corrected), baseline_polynomial(\@x, \@y, $degree, $clips, \@baseline, \@corrected), baseline_asls(\@y, $lambda, $p, $max_iter, $tol, \@baseline, \@corrected, \@work), baseline_blank(\@y, \@blank, $scale, \@baseline, \@corrected), baseline_blank_u(\@y, \@blank, $scale, \@std_y, \@std_blank, \@baseline, \@corrected, \@out_std), find_peaks_work_len($n), find_peaks(\@x, \@y, \@limits, \@peaks, \@work), peak_area(\@x, \@y, $lo, $hi), peak_area_baseline(\@x, \@y, $lo, $hi), peak_area_u(\@x, \@y, \@std_y, $lo, $hi), peak_area_baseline_u(\@x, \@y, \@std_y, $lo, $hi), peak_resolution(\@a, \@b), peak_resolution_u(\@a, \@b, \@std_position, \@std_width), noise_std(\@y), peak_snr(\@peak, $noise), peak_snr_u(\@peak, $noise, $std_prominence, $std_noise)

The resampling and smoothing group. Each name has an C<_f32> twin. The rules follow the list of functions.

=item fft_len(), fft_len(), fft_scratch_len(), fft_scratch_len(), oa_block_len(), oa_block_len(), oa_scratch_len(), oa_scratch_len(), stream_scratch_len(), stream_scratch_len(), wiener_scratch_len(), wiener_scratch_len(), circular_convolve(), circular_convolve(), circular_correlate(), circular_correlate(), circular_convolve_2d(), circular_convolve_2d(), circular_correlate_2d(), circular_correlate_2d(), convolve(), convolve(), correlate(), correlate(), fftconvolve(), fftconvolve(), fftcorrelate(), fftcorrelate(), output_len(), output_len(), method_cost(), method_cost(), choose_method(), choose_method(), oaconvolve(), oaconvolve(), oacorrelate(), oacorrelate(), convolve_auto(), convolve_auto(), correlate_auto(), correlate_auto(), convolve_batch(), convolve_batch(), correlate_batch(), correlate_batch(), convolve_axis(), convolve_axis(), correlate_axis(), correlate_axis(), overlap_save(), overlap_save(), direct_fir(), direct_fir(), wiener_deconvolve(), wiener_deconvolve(), wiener_deconvolve_nsr(), wiener_deconvolve_nsr(), tikhonov_gcv(), tikhonov_gcv(), richardson_lucy(), richardson_lucy(), u_work_len(), u_work_len(), convolve_u(), convolve_u(), correlate_u(), correlate_u(), fftconvolve_u(), fftconvolve_u(), fftcorrelate_u(), fftcorrelate_u(), oaconvolve_u(), oaconvolve_u(), oacorrelate_u(), oacorrelate_u(), circular_convolve_u(), circular_convolve_u(), circular_correlate_u(), circular_correlate_u(), wiener_deconvolve_u(), wiener_deconvolve_u(), wiener_deconvolve_nsr_u(), wiener_deconvolve_nsr_u(), tikhonov_lcurve_u(), tikhonov_lcurve_u(), tikhonov_lcurve(), tikhonov_lcurve(), tikhonov_gcv_u(), tikhonov_gcv_u(), output_len_3d(), output_len_3d(), u3_work_len(), u3_work_len(), circular_convolve_3d(), circular_convolve_3d(), convolve_3d(), convolve_3d(), convolve_3d_u(), convolve_3d_u(), exact_scratch_len(), convolve_exact(), error_kind(), error_kind_name(), version()

The C header lists all argument orders.

=back

C<x> is the signal. C<y> is the observed signal. C<k> is the kernel. C<nx>, C<nk> and C<ny> are their sample counts. C<lens> lists consecutive record lengths within C<x>. C<snr> is a signal-to-noise power ratio. C<nsr> lists noise-to-signal ratios by frequency. C<lambda> is the Tikhonov smoothing strength. C<rows> and C<k_rows> are row counts for flattened row-major grids. C<U> is the signal unit. C<V> is the kernel unit.

List arguments are array references. Lengths and counts are native unsigned C<size_t> whole numbers. Modes are C<0> (full), C<1> (same), and C<2> (valid). Full returns all samples. Same keeps the signal length, starting at C<int((nk - 1) / 2)> in the full result. Valid requires the kernel to fit. Allocate C<out>, C<scratch>, C<history> and C<lane> before the call. On success, C<out> is replaced with exactly the written samples. Scratch and lane contents have no specified meaning after a call. Scratch lengths count complex cells, except for C<richardson_lucy>. The Perl sample arrays contain real numbers only. C<U> is the sample unit. C<V> is the kernel unit.

Each function below throws C<Math::RiceMath::Conv::Error::InvalidInput> for a violated domain or a short buffer. A required length beyond C<size_t> throws C<Math::RiceMath::Conv::Error::NoValue>. These rules apply to the C<_f32> variants too. See L</ERRORS> for loader errors, other C failures and Perl argument errors. Each C<_f32> section inherits the named base function's domains and errors. The base examples use the imports they name. Examples use the arrays below unless a section gives its own setup. Import each function used in an example with C<use Math::RiceMath::Conv qw(...)>. Each C<_f32> example uses its base function's setup and return type. The suffix changes samples and real parameters to C<float>; integer answers stay integers.

    my @x = (1, 2, 3); my @k = (0, 1, 0.5); my @out = (0) x 5; my @scratch = (0) x Math::RiceMath::Conv::fft_scratch_len(3, 3);

C<upfirdn_len>, C<upfirdn>, C<upfirdn_u>, C<resample_poly_len>, C<kaiser_filter_len>, C<kaiser_lowpass>, C<resample_poly>, C<resample_poly_u>, C<resample_poly_kaiser>, C<resample_fourier>, C<resample_fourier_u>, C<savgol_coeffs_work_len>, C<savgol_filter_work_len>, C<savgol_coeffs>, C<savgol_filter>, C<savgol_filter_u>, C<gaussian_kernel_len>, C<gaussian_kernel>, C<gaussian_filter_1d>, C<gaussian_filter_1d_u>, C<gaussian_filter_2d>, C<gaussian_filter_3d>, C<baseline_asls_work_len>, C<baseline_two_ranges>, C<baseline_polynomial>, C<baseline_asls>, C<baseline_blank>, C<baseline_blank_u>, C<find_peaks_work_len>, C<find_peaks>, C<peak_area>, C<peak_area_baseline>, C<peak_area_u>, C<peak_area_baseline_u>, C<peak_resolution>, C<peak_resolution_u>, C<noise_std>, C<peak_snr>, C<peak_snr_u> each with an C<_f32> twin. List arguments are array references in the order of the C header with the length arguments left out. The C<_u> forms take the standard uncertainties as a list and fill C<out_std>. Output lists of C<out>, C<out_std>, C<h>, C<coeffs> and the Gaussian kernel function are replaced with the written samples. The functions return the written count or the length. Edge rules are C<0> reflect, C<1> nearest, C<2> constant, C<3> periodic and, for C<savgol_filter>, C<4> polynomial. Each function below that starts the resampling and smoothing group follows these rules. The page F<docs/perl.md> lists each argument.

=head2 convolve

Combines nearby measurements with your chosen weights. Returns the number of samples written to C<out>, for the chosen mode. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar @k, mode)> samples. Example: C<< my $n = convolve(\@x, \@k, 0, \@out); >>.

=head2 convolve_f32

Same operation, inputs, limits, return type and errors as L</convolve>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::convolve_f32(\@x, \@k, 0, \@out); >>.

=head2 correlate

Shows where a known pattern matches your measurements. Returns the number of samples written to C<out>, for the chosen mode. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar @k, mode)> samples. Example: C<< my $n = correlate(\@x, \@k, 0, \@out); >>.

=head2 correlate_f32

Same operation, inputs, limits, return type and errors as L</correlate>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::correlate_f32(\@x, \@k, 0, \@out); >>.

=head2 fftconvolve

Applies your filter to a whole signal with a fast transform. Returns the number of samples written to C<out>, for the chosen mode. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar @k, mode)> samples. C<scratch>: at least C<fft_scratch_len(scalar @x, scalar @k)>. Example: C<< my $n = fftconvolve(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 fftconvolve_f32

Same operation, inputs, limits, return type and errors as L</fftconvolve>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::fftconvolve_f32(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 fftcorrelate

Compares a pattern with a whole signal with a fast transform. Returns the number of samples written to C<out>, for the chosen mode. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar @k, mode)> samples. C<scratch>: at least C<fft_scratch_len(scalar @x, scalar @k)>. Example: C<< my $n = fftcorrelate(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 fftcorrelate_f32

Same operation, inputs, limits, return type and errors as L</fftcorrelate>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::fftcorrelate_f32(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 oaconvolve

Filters a long record in smaller pieces. Returns the number of samples written to C<out>, for the chosen mode. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar @k, mode)> samples. C<scratch>: at least C<oa_scratch_len(scalar @x, scalar @k)>. Example: C<< my @scratch = (0) x Math::RiceMath::Conv::oa_scratch_len(3, 3); my $n = oaconvolve(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 oaconvolve_f32

Same operation, inputs, limits, return type and errors as L</oaconvolve>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::oaconvolve_f32(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 oacorrelate

Searches a long record for a short pattern in smaller pieces. Returns the number of samples written to C<out>, for the chosen mode. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar @k, mode)> samples. C<scratch>: at least C<oa_scratch_len(scalar @x, scalar @k)>. Example: C<< my @scratch = (0) x Math::RiceMath::Conv::oa_scratch_len(3, 3); my $n = oacorrelate(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 oacorrelate_f32

Same operation, inputs, limits, return type and errors as L</oacorrelate>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::oacorrelate_f32(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 convolve_auto

Applies your filter and chooses how to do the work. Returns the number of samples written to C<out>, for the chosen mode. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar @k, mode)> samples. C<scratch>: at least C<fft_scratch_len(scalar @x, scalar @k)>; required even for a direct choice. Example: C<< my $n = convolve_auto(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 convolve_auto_f32

Same operation, inputs, limits, return type and errors as L</convolve_auto>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::convolve_auto_f32(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 correlate_auto

Finds pattern matches and chooses how to do the work. Returns the number of samples written to C<out>, for the chosen mode. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs C<scalar @k <= scalar @x>. C<out>: at least C<output_len(scalar @x, scalar @k, mode)> samples. C<scratch>: at least C<fft_scratch_len(scalar @x, scalar @k)>; required even for a direct choice. Example: C<< my $n = correlate_auto(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 correlate_auto_f32

Same operation, inputs, limits, return type and errors as L</correlate_auto>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::correlate_auto_f32(\@x, \@k, 0, \@out, \@scratch); >>.

=head2 circular_convolve

Filters a repeating record. Writes and returns C<scalar @x> samples in C<U·V>. C<x>: at least one sample; sample values are not restricted. C<k>: nonempty and no longer than C<x>. C<out>: at least C<scalar @x> samples. Example: C<< my @x = (1, 2, 3, 4); my @k = (1, 1, 0, 0); my @out = (0) x 4; my $n = circular_convolve(\@x, \@k, \@out); >>.

=head2 circular_convolve_f32

Same operation, inputs, limits, return type and errors as L</circular_convolve>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::circular_convolve_f32(\@x, \@k, \@out); >>.

=head2 circular_correlate

Finds pattern matches in a repeating record. It also compares positions that cross the end of the record. Writes and returns C<scalar @x> samples in C<U·V>. C<x>: at least one sample; sample values are not restricted. C<k>: nonempty and no longer than C<x>. C<out>: at least C<scalar @x> samples. Example: C<< my @x = (1, 2, 3, 4); my @k = (1, 1, 0, 0); my @out = (0) x 4; my $n = circular_correlate(\@x, \@k, \@out); >>.

=head2 circular_correlate_f32

Same operation, inputs, limits, return type and errors as L</circular_correlate>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::circular_correlate_f32(\@x, \@k, \@out); >>.

=head2 circular_convolve_2d

Filters a grid whose opposite edges join. Writes and returns C<scalar @x> samples in C<U·V>. C<x>: a nonempty row-major grid; sample values are not restricted. C<k>: a nonempty row-major grid; each grid dimension must fit inside the corresponding signal dimension. C<out>: at least C<scalar @x> samples. C<rows>: positive and divides C<scalar @x> exactly. C<k_rows>: positive and divides C<scalar @k> exactly. Example: C<< my @x = (1, 2, 3, 4); my @k = (1, 1, 0, 0); my @out = (0) x 4; my $n = circular_convolve_2d(\@x, 2, \@k, 2, \@out); >>.

=head2 circular_convolve_2d_f32

Same operation, inputs, limits, return type and errors as L</circular_convolve_2d>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::circular_convolve_2d_f32(\@x, 2, \@k, 2, \@out); >>.

=head2 circular_correlate_2d

Finds where a small pattern matches a repeating grid. Matches can cross either pair of opposite edges. Writes and returns C<scalar @x> samples in C<U·V>. C<x>: a nonempty row-major grid; sample values are not restricted. C<k>: a nonempty row-major grid; each grid dimension must fit inside the corresponding signal dimension. C<out>: at least C<scalar @x> samples. C<rows>: positive and divides C<scalar @x> exactly. C<k_rows>: positive and divides C<scalar @k> exactly. Example: C<< my @x = (1, 2, 3, 4); my @k = (1, 1, 0, 0); my @out = (0) x 4; my $n = circular_correlate_2d(\@x, 2, \@k, 2, \@out); >>.

=head2 circular_correlate_2d_f32

Same operation, inputs, limits, return type and errors as L</circular_correlate_2d>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::circular_correlate_2d_f32(\@x, 2, \@k, 2, \@out); >>.

=head2 convolve_batch

Filters several separate records with one set of weights. Writes each record result in record order and returns their total sample count. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs the kernel to fit every record. C<out>: space for the sum of C<output_len> over all records. C<lens>: nonempty, all positive, with a checked sum equal to C<scalar @x>. C<scratch>: at least C<fft_scratch_len(max(lens), scalar @k)>. Example: C<< my @x = (1, 2, 3, 4, 5); my @k = (0, 1, 0.5); my @out = (0) x 9; my @scratch = (0) x fft_scratch_len(3, 3); my $n = convolve_batch(\@x, [3, 2], \@k, 0, \@out, \@scratch); >>.

=head2 convolve_batch_f32

Same operation, inputs, limits, return type and errors as L</convolve_batch>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::convolve_batch_f32(\@x, [3, 2], \@k, 0, \@out, \@scratch); >>.

=head2 correlate_batch

Finds pattern matches in several separate records with one set of weights. Writes each record result in record order and returns their total sample count. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs the kernel to fit every record. C<out>: space for the sum of C<output_len> over all records. C<lens>: nonempty, all positive, with a checked sum equal to C<scalar @x>. C<scratch>: at least C<fft_scratch_len(max(lens), scalar @k)>. Example: C<< my @x = (1, 2, 3, 4, 5); my @k = (0, 1, 0.5); my @out = (0) x 9; my @scratch = (0) x fft_scratch_len(3, 3); my $n = correlate_batch(\@x, [3, 2], \@k, 0, \@out, \@scratch); >>.

=head2 correlate_batch_f32

Same operation, inputs, limits, return type and errors as L</correlate_batch>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::correlate_batch_f32(\@x, [3, 2], \@k, 0, \@out, \@scratch); >>.

=head2 convolve_axis

Filters each row or column of a grid separately. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs the kernel to fit the selected axis. C<out>: at least the product of the unchanged dimension and C<output_len(shape[axis], scalar @k, mode)>. C<shape>: exactly C<[rows, cols]>, both positive; their checked product equals C<scalar @x>. C<axis>: C<0> for columns or C<1> for rows. C<scratch>: at least C<fft_scratch_len(shape[axis], scalar @k)>. C<lane>: for axis 0, at least C<shape[0] + m>, where C<m = output_len(shape[0], scalar @k, mode)>; axis 1 accepts an empty buffer. Example: C<< my @x = (1, 2, 3, 4, 5, 6); my @k = (1, 1); my @out = (0) x 6; my @scratch = (0) x fft_scratch_len(3, 2); my @lane = (0) x 3; my $n = convolve_axis(\@x, [2, 3], 1, \@k, 1, \@out, \@scratch, \@lane); >>.

=head2 convolve_axis_f32

Same operation, inputs, limits, return type and errors as L</convolve_axis>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::convolve_axis_f32(\@x, [2, 3], 1, \@k, 1, \@out, \@scratch, \@lane); >>.

=head2 correlate_axis

Finds pattern matches in each row or column of a grid separately. Writes a row-major grid with the selected dimension replaced by its output length; returns the total sample count. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<mode>: C<Valid> needs the kernel to fit the selected axis. C<out>: at least the product of the unchanged dimension and C<output_len(shape[axis], scalar @k, mode)>. C<shape>: exactly C<[rows, cols]>, both positive; their checked product equals C<scalar @x>. C<axis>: C<0> for columns or C<1> for rows. C<scratch>: at least C<fft_scratch_len(shape[axis], scalar @k)>. C<lane>: for axis 0, at least C<shape[0] + m>, where C<m = output_len(shape[0], scalar @k, mode)>; axis 1 accepts an empty buffer. Example: C<< my @x = (1, 2, 3, 4, 5, 6); my @k = (1, 1); my @out = (0) x 6; my @scratch = (0) x fft_scratch_len(3, 2); my @lane = (0) x 3; my $n = correlate_axis(\@x, [2, 3], 1, \@k, 1, \@out, \@scratch, \@lane); >>.

=head2 correlate_axis_f32

Same operation, inputs, limits, return type and errors as L</correlate_axis>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::correlate_axis_f32(\@x, [2, 3], 1, \@k, 1, \@out, \@scratch, \@lane); >>.

=head2 overlap_save

Filters a complete record with the stream filter. Writes and returns C<scalar @x + scalar @k - 1> samples and resets history. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<out>: at least C<scalar @x + scalar @k - 1> samples. C<history>: exactly C<scalar @k - 1> elements. C<block>: at least 1. C<scratch>: at least C<stream_scratch_len(scalar @k, block)>. Example: C<< my @x = (1, 2, 3, 4, 5); my @k = (0, 1, 0.5); my @out = (0) x 7; my @scratch = (0) x stream_scratch_len(3, 4); my @history = (0, 0); my $n = overlap_save(\@x, \@k, 4, \@out, \@scratch, \@history); >>.

=head2 overlap_save_f32

Same operation, inputs, limits, return type and errors as L</overlap_save>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::overlap_save_f32(\@x, \@k, 4, \@out, \@scratch, \@history); >>.

=head2 direct_fir

Filters a complete record with the stream filter. Writes and returns C<scalar @x + scalar @k - 1> samples and resets history. C<x>: at least one sample; sample values are not restricted. C<k>: at least one weight; sample values are not restricted. C<out>: at least C<scalar @x + scalar @k - 1> samples. C<history>: exactly C<scalar @k - 1> elements. Example: C<< my @x = (1, 2, 3, 4, 5); my @k = (0, 1, 0.5); my @out = (0) x 7; my @history = (0, 0); my $n = direct_fir(\@x, \@k, \@out, \@history); >>.

=head2 direct_fir_f32

Same operation, inputs, limits, return type and errors as L</direct_fir>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::direct_fir_f32(\@x, \@k, \@out, \@history); >>.

=head2 wiener_deconvolve

Estimates a record before a known filter changed it. Writes and returns C<scalar @y> estimated samples in C<U>; the model joins the end to the start. C<y>: length is a nonzero power of two; sample values are not restricted. C<k>: between 1 and C<scalar @y> elements; sample values are not restricted. C<snr>: no unit; finite and greater than zero. C<out>: at least C<scalar @y> samples. C<scratch>: at least C<wiener_scratch_len(scalar @y)>. Example: C<< my @y = (1, 2, 3, 4); my @k = (1, 0.5, 0, 0); my @out = (0) x 4; my @scratch = (0) x wiener_scratch_len(4); my $n = wiener_deconvolve(\@y, \@k, 100, \@out, \@scratch); >>.

=head2 wiener_deconvolve_f32

Same operation, inputs, limits, return type and errors as L</wiener_deconvolve>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::wiener_deconvolve_f32(\@y, \@k, 100, \@out, \@scratch); >>.

=head2 wiener_deconvolve_nsr

Estimates a record before filtering with a different noise level for each frequency. Writes and returns C<scalar @y> estimated samples in C<U>; the model joins the end to the start. C<y>: length is a nonzero power of two; sample values are not restricted. C<k>: between 1 and C<scalar @y> elements; sample values are not restricted. C<nsr>: no unit; exactly C<scalar @y> finite positive values in FFT bin order. C<out>: at least C<scalar @y> samples. C<scratch>: at least C<wiener_scratch_len(scalar @y)>. Example: C<< my @y = (1, 2, 3, 4); my @k = (1, 0.5, 0, 0); my @out = (0) x 4; my @scratch = (0) x wiener_scratch_len(4); my @nsr = (0.01, 0.01, 0.01, 0.01); my $n = wiener_deconvolve_nsr(\@y, \@k, \@nsr, \@out, \@scratch); >>.

=head2 wiener_deconvolve_nsr_f32

Same operation, inputs, limits, return type and errors as L</wiener_deconvolve_nsr>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::wiener_deconvolve_nsr_f32(\@y, \@k, \@nsr, \@out, \@scratch); >>.

=head2 tikhonov_gcv

Scores a smoothing setting for a blurred record. Compare scores for several settings when you need help choosing a strength. Returns one GCV score in squared observation units (C<U²>); smaller scores indicate a better setting by this rule. C<y>: length is a nonzero power of two; sample values are not restricted. C<k>: between 1 and C<scalar @y> elements; sample values are not restricted. C<lambda>: no unit; finite and greater than zero. C<scratch>: at least C<wiener_scratch_len(scalar @y)>. Example: C<< my @y = (1, 2, 3, 4); my @k = (1, 0.5, 0, 0); my @scratch = (0) x wiener_scratch_len(4); printf "%.6g\n", tikhonov_gcv(\@y, \@k, 0.1, \@scratch); >>.

=head2 tikhonov_gcv_f32

Same operation, inputs, limits, return type and errors as L</tikhonov_gcv>. Uses C<float> for real values. Example: C<< printf "%.6g\n", Math::RiceMath::Conv::tikhonov_gcv_f32(\@y, \@k, 0.1, \@scratch); >>.

=head2 richardson_lucy

Estimates a nonnegative record before a known filter spread it out. Writes and returns C<scalar @y> estimated samples in C<U> for a circular filter model. C<y>: nonempty, finite, and nonnegative. C<k>: nonempty, finite, nonnegative, no longer than C<y>, and with sum greater than zero. C<iterations>: at least 1; no unit. C<out>: at least C<scalar @y> samples. C<scratch>: at least C<2 * scalar @y> samples. Example: C<< my @y = (1, 2, 3, 2, 1); my @k = (0.25, 0.5, 0.25); my @out = (0) x 5; my @scratch = (0) x 15; my $n = richardson_lucy(\@y, \@k, 5, \@out, \@scratch); >>.

=head2 richardson_lucy_f32

Same operation, inputs, limits, return type and errors as L</richardson_lucy>. Uses C<float> for real values. Example: C<< my $n = Math::RiceMath::Conv::richardson_lucy_f32(\@y, \@k, 5, \@out, \@scratch); >>.

=head2 method_cost

Estimates how much arithmetic a filter method will need. Returns an estimated real-operation count, capped at C<size_t maximum>; it is not a time in seconds. Direct counts saturate without failure. C<method>: C<0> direct, C<1> FFT, or C<2> overlap-add. C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. C<complex>: C<0> for real samples or C<1> for complex samples. Example: C<< print method_cost(0, 3, 3, 0); >>.

=head2 method_cost_f32

Same operation, inputs, limits, return type and errors as L</method_cost>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::method_cost_f32(0, 3, 3, 0); >>.

=head2 choose_method

Suggests a filter method from the record and filter sizes. Returns integer code C<0> (direct), C<1> (FFT), or C<2> (overlap-add); ties prefer them in that order. A false C<finite> selects C<0>. Unavailable transform sizes are skipped. C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. C<complex>: C<0> for real samples or C<1> for complex samples. C<finite>: C<0> if any sample is not finite, otherwise C<1>. Example: C<< print choose_method(3, 3, 0, 1); >>.

=head2 choose_method_f32

Same operation, inputs, limits, return type and errors as L</choose_method>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::choose_method_f32(3, 3, 0, 1); >>.

=head2 output_len

Tells you how much output space your chosen part of the result needs. Returns a sample count: C<nx + nk - 1> for Full, C<nx> for Same, or C<nx - nk + 1> for Valid. C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. C<mode>: C<Valid> requires C<nk <= nx>. Example: C<< print output_len(3, 3, 0); >>.

=head2 output_len_f32

Same operation, inputs, limits, return type and errors as L</output_len>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::output_len_f32(3, 3, 0); >>.

=head2 fft_len

Tells you how long a transform must be to filter the whole record. Returns the smallest power of two at least C<nx + nk - 1>, in samples. C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. Example: C<< print fft_len(3, 3); >>.

=head2 fft_len_f32

Same operation, inputs, limits, return type and errors as L</fft_len>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::fft_len_f32(3, 3); >>.

=head2 fft_scratch_len

Tells you how much work space a whole-record transform needs. Returns C<2 * L + L / 2> complex elements, where C<L = fft_len(nx, nk)>. C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. Example: C<< print fft_scratch_len(3, 3); >>.

=head2 fft_scratch_len_f32

Same operation, inputs, limits, return type and errors as L</fft_scratch_len>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::fft_scratch_len_f32(3, 3); >>.

=head2 oa_block_len

Tells you the transform size for filtering in smaller pieces. Returns an FFT length C<N> in samples. It is the smaller of C<fft_len(nx, nk)> and the next power of two at least C<8 * nk>; if the latter cannot fit, it uses the full FFT length. Each block holds C<N - nk + 1> input samples. C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. Example: C<< print oa_block_len(3, 3); >>.

=head2 oa_block_len_f32

Same operation, inputs, limits, return type and errors as L</oa_block_len>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::oa_block_len_f32(3, 3); >>.

=head2 oa_scratch_len

Tells you how much work space piece-by-piece filtering needs. Returns C<2 * N + N / 2> complex elements, where C<N = oa_block_len(nx, nk)>. C<nx>: 1 to C<size_t maximum>. C<nk>: 1 to C<size_t maximum>. Example: C<< print oa_scratch_len(3, 3); >>.

=head2 oa_scratch_len_f32

Same operation, inputs, limits, return type and errors as L</oa_scratch_len>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::oa_scratch_len_f32(3, 3); >>.

=head2 stream_scratch_len

Tells you how much work space a stream filter needs. Returns C<2 * N + N / 2> complex elements, where C<N> is the smallest power of two at least C<block + nk - 1>. C<nk>: at least 1. C<block>: at least 1. Example: C<< print stream_scratch_len(3, 4); >>.

=head2 stream_scratch_len_f32

Same operation, inputs, limits, return type and errors as L</stream_scratch_len>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::stream_scratch_len_f32(3, 4); >>.

=head2 wiener_scratch_len

Tells you how much work space transform-based signal recovery needs. Returns C<2 * ny + ny / 2> complex elements. C<ny>: a nonzero power of two. Example: C<< print wiener_scratch_len(4); >>.

=head2 wiener_scratch_len_f32

Same operation, inputs, limits, return type and errors as L</wiener_scratch_len>. Uses C<float> for real values. Example: C<< print Math::RiceMath::Conv::wiener_scratch_len_f32(4); >>.

=head2 u_work_len

Call C<u_work_len(nx, nk, mode)>. Lists are array references. Returns the required buffer length. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 u_work_len_f32

Call C<u_work_len_f32(nx, nk, mode)>. Lists are array references. Returns the required buffer length. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 convolve_u

Call C<convolve_u(x, k, std_dev, std_dev_k, mode, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 convolve_u_f32

Call C<convolve_u_f32(x, k, std_dev, std_dev_k, mode, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 correlate_u

Call C<correlate_u(x, k, std_dev, std_dev_k, mode, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 correlate_u_f32

Call C<correlate_u_f32(x, k, std_dev, std_dev_k, mode, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 fftconvolve_u

Call C<fftconvolve_u(x, k, std_dev, std_dev_k, mode, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 fftconvolve_u_f32

Call C<fftconvolve_u_f32(x, k, std_dev, std_dev_k, mode, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 fftcorrelate_u

Call C<fftcorrelate_u(x, k, std_dev, std_dev_k, mode, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 fftcorrelate_u_f32

Call C<fftcorrelate_u_f32(x, k, std_dev, std_dev_k, mode, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 oaconvolve_u

Call C<oaconvolve_u(x, k, std_dev, std_dev_k, mode, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 oaconvolve_u_f32

Call C<oaconvolve_u_f32(x, k, std_dev, std_dev_k, mode, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 oacorrelate_u

Call C<oacorrelate_u(x, k, std_dev, std_dev_k, mode, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 oacorrelate_u_f32

Call C<oacorrelate_u_f32(x, k, std_dev, std_dev_k, mode, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 circular_convolve_u

Call C<circular_convolve_u(x, k, std_dev, std_dev_k, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 circular_convolve_u_f32

Call C<circular_convolve_u_f32(x, k, std_dev, std_dev_k, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 circular_correlate_u

Call C<circular_correlate_u(x, k, std_dev, std_dev_k, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 circular_correlate_u_f32

Call C<circular_correlate_u_f32(x, k, std_dev, std_dev_k, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 wiener_deconvolve_u

Call C<wiener_deconvolve_u(y, k, snr, std_dev, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 wiener_deconvolve_u_f32

Call C<wiener_deconvolve_u_f32(y, k, snr, std_dev, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 wiener_deconvolve_nsr_u

Call C<wiener_deconvolve_nsr_u(y, k, nsr, std_dev, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 wiener_deconvolve_nsr_u_f32

Call C<wiener_deconvolve_nsr_u_f32(y, k, nsr, std_dev, out_std, work, scratch, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 tikhonov_lcurve_u

Call C<tikhonov_lcurve_u(y, k, std_dev, out_std, work, scratch, out)>. Lists are array references. Returns the selected lambda; the solution is written to out. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 tikhonov_lcurve_u_f32

Call C<tikhonov_lcurve_u_f32(y, k, std_dev, out_std, work, scratch, out)>. Lists are array references. Returns the selected lambda; the solution is written to out. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 tikhonov_lcurve

Call C<tikhonov_lcurve(y, k, scratch, out)>. Lists are array references. Returns the selected lambda; the solution is written to out. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 tikhonov_lcurve_f32

Call C<tikhonov_lcurve_f32(y, k, scratch, out)>. Lists are array references. Returns the selected lambda; the solution is written to out. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 tikhonov_gcv_u

Call C<tikhonov_gcv_u(y, k, lambda, std_dev, work, scratch)>. Lists are array references. Returns the [score, score_std]. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 tikhonov_gcv_u_f32

Call C<tikhonov_gcv_u_f32(y, k, lambda, std_dev, work, scratch)>. Lists are array references. Returns the [score, score_std]. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 output_len_3d

Call C<output_len_3d(shape, k_shape, mode)>. Lists are array references. Returns the required buffer length. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 output_len_3d_f32

Call C<output_len_3d_f32(shape, k_shape, mode)>. Lists are array references. Returns the required buffer length. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 u3_work_len

Call C<u3_work_len(shape, k_shape, mode)>. Lists are array references. Returns the required buffer length. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 u3_work_len_f32

Call C<u3_work_len_f32(shape, k_shape, mode)>. Lists are array references. Returns the required buffer length. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 circular_convolve_3d

Call C<circular_convolve_3d(x, shape, k, k_shape, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 circular_convolve_3d_f32

Call C<circular_convolve_3d_f32(x, shape, k, k_shape, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 convolve_3d

Call C<convolve_3d(x, shape, k, k_shape, mode, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 convolve_3d_f32

Call C<convolve_3d_f32(x, shape, k, k_shape, mode, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 convolve_3d_u

Call C<convolve_3d_u(x, shape, k, k_shape, std_dev, std_dev_k, mode, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 convolve_3d_u_f32

Call C<convolve_3d_u_f32(x, shape, k, k_shape, std_dev, std_dev_k, mode, out_std, work, out)>. Lists are array references. Returns the written sample count. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 exact_scratch_len

Call C<exact_scratch_len(nx, nk)>. Lists are array references. Returns the required buffer length. Samples and standard uncertainties have the same sample unit. The kernel has its kernel unit; convolution outputs have the product unit. Counts and shapes are dimensionless. Scratch lengths count complex elements, except real work buffers. Standard uncertainties assume independent sample errors. Invalid uncertainty input names C<std_dev> or C<std_dev_k>.

=head2 convolve_exact

C ABI operation with inputs C<x nx k nk scratch nscratch out_lo out_hi nout written>. List arguments are array references; counts are inferred from their buffers. Samples and standard uncertainties share sample units. Shape entries and lengths are dimensionless integers. Returns the written count, or the scalar helper result. L-curve calls return lambda and write the solution to C<out>; GCV uncertainty returns C<[score, score_std]>. Standard uncertainties assume independent sample errors.

=head2 error_kind

C ABI operation with inputs C<code>. List arguments are array references; counts are inferred from their buffers. Samples and standard uncertainties share sample units. Shape entries and lengths are dimensionless integers. Returns the written count, or the scalar helper result. L-curve calls return lambda and write the solution to C<out>; GCV uncertainty returns C<[score, score_std]>. Standard uncertainties assume independent sample errors.

=head2 error_kind_name

C ABI operation with inputs C<code>. List arguments are array references; counts are inferred from their buffers. Samples and standard uncertainties share sample units. Shape entries and lengths are dimensionless integers. Returns the written count, or the scalar helper result. L-curve calls return lambda and write the solution to C<out>; GCV uncertainty returns C<[score, score_std]>. Standard uncertainties assume independent sample errors.

=head2 version

C ABI operation with inputs C<>. List arguments are array references; counts are inferred from their buffers. Samples and standard uncertainties share sample units. Shape entries and lengths are dimensionless integers. Returns the written count, or the scalar helper result. L-curve calls return lambda and write the solution to C<out>; GCV uncertainty returns C<[score, score_std]>. Standard uncertainties assume independent sample errors.

=head2 upfirdn_len

Tells you how many samples upfirdn writes. Call: C<upfirdn_len($nx, $nh, $up, $down)>. Returns the number of samples `upfirdn` writes. It applies the closed-form length of the zero-stuffed convolution.

=head2 upfirdn_len_f32

The C<float> twin of C<upfirdn_len>. It takes the same arguments.

=head2 upfirdn

Inserts zeros, filters, and keeps one sample in each group. Use it with a filter of your own. Call: C<upfirdn(\@x, \@h, $up, $down, \@out)>. Returns the number of samples written to `out`. Each output is one ordered sum over the taps that overlap a sample of `x`.

=head2 upfirdn_f32

The C<float> twin of C<upfirdn>. It takes the same arguments.

=head2 upfirdn_u

Does the same as upfirdn and also gives the uncertainty of each output. Call: C<upfirdn_u(\@x, \@h, $up, $down, \@std_dev, \@out, \@out_std)>. Returns the written count. `out_std` receives the standard uncertainty of each output. Independent errors add in quadrature with the squared taps as weights.

=head2 upfirdn_u_f32

The C<float> twin of C<upfirdn_u>. It takes the same arguments.

=head2 resample_poly_len

Tells you how many samples the polyphase resampler writes. Call: C<resample_poly_len($nx, $up, $down)>. Returns the number of samples `resample_poly` writes. The length is `ceil(nx * up / down)` after the ratio is reduced.

=head2 resample_poly_len_f32

The C<float> twin of C<resample_poly_len>. It takes the same arguments.

=head2 kaiser_filter_len

Tells you how many taps the designed low-pass filter has. Call: C<kaiser_filter_len($up, $down, $half_width)>. Returns the number of taps. The length is `2 * half_width * max(up, down) + 1` after the ratio is reduced.

=head2 kaiser_filter_len_f32

The C<float> twin of C<kaiser_filter_len>. It takes the same arguments.

=head2 kaiser_lowpass

Designs the low-pass filter that resample_poly_kaiser uses. Call: C<kaiser_lowpass($up, $down, $half_width, $beta, \@h)>. Returns the number of taps written to `h`. The taps are a windowed sinc with a Kaiser window.

=head2 kaiser_lowpass_f32

The C<float> twin of C<kaiser_lowpass>. It takes the same arguments.

=head2 resample_poly

Changes the sample rate by up / down with a filter of your own and keeps sample 0 at time 0. Call: C<resample_poly(\@x, $up, $down, \@h, \@out)>. Returns the number of samples written to `out`. It sums only the taps that meet a sample of `x`, after it removes the filter delay.

=head2 resample_poly_f32

The C<float> twin of C<resample_poly>. It takes the same arguments.

=head2 resample_poly_u

Does the same as resample_poly and also gives the uncertainty of each output. Call: C<resample_poly_u(\@x, $up, $down, \@h, \@std_dev, \@out, \@out_std)>. Returns the written count. `out_std` receives the standard uncertainty of each output. Independent errors add in quadrature with the squared taps as weights.

=head2 resample_poly_u_f32

The C<float> twin of C<resample_poly_u>. It takes the same arguments.

=head2 resample_poly_kaiser

Changes the sample rate by up / down with a Kaiser low-pass filter that the library designs. This is the plain call. Call: C<resample_poly_kaiser(\@x, $up, $down, $half_width, $beta, \@out, \@filter)>. Returns the number of samples written to `out`. `filter` receives the designed taps. It designs the filter with `kaiser_lowpass` and calls `resample_poly`.

=head2 resample_poly_kaiser_f32

The C<float> twin of C<resample_poly_kaiser>. It takes the same arguments.

=head2 resample_fourier

Resamples a periodic signal to a new length. Call: C<resample_fourier(\@x, \@out)>. Returns the number of samples written to `out`. It sums the Fourier terms of the signal at the new sample times.

=head2 resample_fourier_f32

The C<float> twin of C<resample_fourier>. It takes the same arguments.

=head2 resample_fourier_u

Does the same as resample_fourier and also gives the uncertainty of each output. Call: C<resample_fourier_u(\@x, \@std_dev, \@out, \@out_std)>. Returns the written count. `out_std` receives the standard uncertainty of each output. Independent errors add in quadrature with the squared terms as weights.

=head2 resample_fourier_u_f32

The C<float> twin of C<resample_fourier_u>. It takes the same arguments.

=head2 savgol_coeffs_work_len

Tells you how many f64 work values savgol_coeffs needs. Call: C<savgol_coeffs_work_len($window, $degree)>. Returns the number of `double` work values. It is the size of the least-squares system.

=head2 savgol_coeffs_work_len_f32

The C<float> twin of C<savgol_coeffs_work_len>. It takes the same arguments.

=head2 savgol_filter_work_len

Tells you how many f64 work values savgol_filter and savgol_filter_u need. Call: C<savgol_filter_work_len($window, $degree)>. Returns the number of `double` work values. It is the size of the weights plus the edge fits.

=head2 savgol_filter_work_len_f32

The C<float> twin of C<savgol_filter_work_len>. It takes the same arguments.

=head2 savgol_coeffs

Gives the weights of a Savitzky-Golay window, for smoothing or for a derivative. Call: C<savgol_coeffs($window, $degree, $deriv, $delta, \@coeffs, \@work)>. Returns the number of weights written. It solves the least-squares problem in `double` arithmetic.

=head2 savgol_coeffs_f32

The C<float> twin of C<savgol_coeffs>. It takes the same arguments.

=head2 savgol_filter

Smooths a signal, or takes its derivative, and keeps the height and width of peaks. Call: C<savgol_filter(\@x, $window, $degree, $deriv, $delta, $edge, $cval, \@out, \@work)>. Returns the number of samples written to `out`. It sums the window weights in `double` arithmetic.

=head2 savgol_filter_f32

The C<float> twin of C<savgol_filter>. It takes the same arguments.

=head2 savgol_filter_u

Does the same as savgol_filter and also gives the uncertainty of each output. Call: C<savgol_filter_u(\@x, $window, $degree, $deriv, $delta, $edge, $cval, \@std_dev, \@out, \@out_std, \@work)>. Returns the written count. `out_std` receives the standard uncertainty of each output. Independent errors add in quadrature with the squared weights.

=head2 savgol_filter_u_f32

The C<float> twin of C<savgol_filter_u>. It takes the same arguments.

=head2 gaussian_kernel_len

Tells you how many taps a Gaussian kernel has. Call: C<gaussian_kernel_len($sigma, $truncate)>. Returns the number of taps. The length is `2 * floor(truncate * sigma + 0.5) + 1`.

=head2 gaussian_kernel_len_f32

The C<float> twin of C<gaussian_kernel_len>. It takes the same arguments.

=head2 gaussian_kernel

Gives the sampled Gaussian kernel or its first or second derivative. Call: C<gaussian_kernel($sigma, $order, $truncate, \@kernel)>. Returns the number of taps written. The taps sample the Gaussian and are scaled to sum to 1 for order 0.

=head2 gaussian_kernel_f32

The C<float> twin of C<gaussian_kernel>. It takes the same arguments.

=head2 gaussian_filter_1d

Blurs a signal with a Gaussian, or takes its smoothed derivative. Call: C<gaussian_filter_1d(\@x, $sigma, $order, $truncate, $edge, $cval, \@kernel, \@out)>. Returns the number of samples written to `out`. It convolves with the sampled kernel and the chosen edge rule.

=head2 gaussian_filter_1d_f32

The C<float> twin of C<gaussian_filter_1d>. It takes the same arguments.

=head2 gaussian_filter_1d_u

Does the same as gaussian_filter_1d and also gives the uncertainty of each output. Call: C<gaussian_filter_1d_u(\@x, $sigma, $order, $truncate, $edge, $cval, \@std_dev, \@kernel, \@out, \@out_std)>. Returns the written count. `out_std` receives the standard uncertainty of each output. Independent errors add in quadrature with the squared taps.

=head2 gaussian_filter_1d_u_f32

The C<float> twin of C<gaussian_filter_1d_u>. It takes the same arguments.

=head2 gaussian_filter_2d

Blurs an image with a Gaussian, or takes a smoothed derivative along one axis. Call: C<gaussian_filter_2d(\@x, \@shape, \@sigma, \@order, $truncate, $edge, $cval, \@kernel, \@work, \@out)>. Returns the number of samples written to `out`. It filters along each axis in turn with the same kernel rule.

=head2 gaussian_filter_2d_f32

The C<float> twin of C<gaussian_filter_2d>. It takes the same arguments.

=head2 gaussian_filter_3d

Blurs a volume with a Gaussian, or takes a smoothed derivative along one axis. Call: C<gaussian_filter_3d(\@x, \@shape, \@sigma, \@order, $truncate, $edge, $cval, \@kernel, \@work, \@out)>. Returns the number of samples written to `out`. It filters along each axis in turn with the same kernel rule.

=head2 gaussian_filter_3d_f32

The C<float> twin of C<gaussian_filter_3d>. It takes the same arguments.

=head2 baseline_asls_work_len

Tells you how many `f64` work values `baseline_asls` needs. Call: C<baseline_asls_work_len($n)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 baseline_asls_work_len_f32

The C<float> twin of C<baseline_asls_work_len>. It takes the same arguments.

=head2 baseline_two_ranges

Draws the best straight line through two stretches of the curve that hold no peak, and subtracts it. Call: C<baseline_two_ranges(\@x, \@y, \@left, \@right, \@baseline, \@corrected)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 baseline_two_ranges_f32

The C<float> twin of C<baseline_two_ranges>. It takes the same arguments.

=head2 baseline_polynomial

Fits a low-degree polynomial under the curve, ignoring points that stick up into peaks, and subtracts it. Call: C<baseline_polynomial(\@x, \@y, $degree, $clips, \@baseline, \@corrected)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 baseline_polynomial_f32

The C<float> twin of C<baseline_polynomial>. It takes the same arguments.

=head2 baseline_asls

Finds a smooth baseline that stays under the peaks, and subtracts it. Call: C<baseline_asls(\@y, $lambda, $p, $max_iter, $tol, \@baseline, \@corrected, \@work)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 baseline_asls_f32

The C<float> twin of C<baseline_asls>. It takes the same arguments.

=head2 baseline_blank

Subtracts a curve measured without the sample, times a scale factor. Call: C<baseline_blank(\@y, \@blank, $scale, \@baseline, \@corrected)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 baseline_blank_f32

The C<float> twin of C<baseline_blank>. It takes the same arguments.

=head2 baseline_blank_u

Does the same as `baseline_blank` and also gives the uncertainty of each corrected value. Call: C<baseline_blank_u(\@y, \@blank, $scale, \@std_y, \@std_blank, \@baseline, \@corrected, \@out_std)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 baseline_blank_u_f32

The C<float> twin of C<baseline_blank_u>. It takes the same arguments.

=head2 find_peaks_work_len

Tells you how many `usize` work values `find_peaks` needs. Call: C<find_peaks_work_len($n)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 find_peaks_work_len_f32

The C<float> twin of C<find_peaks_work_len>. It takes the same arguments.

=head2 find_peaks

Finds the peaks of a curve and measures position, height, prominence, bases and width. Call: C<find_peaks(\@x, \@y, \@limits, \@peaks, \@work)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 find_peaks_f32

The C<float> twin of C<find_peaks>. It takes the same arguments.

=head2 peak_area

Gives the area under the curve between two axis values. Call: C<peak_area(\@x, \@y, $lo, $hi)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 peak_area_f32

The C<float> twin of C<peak_area>. It takes the same arguments.

=head2 peak_area_baseline

Gives the area of a peak above the straight line between its two limits. Call: C<peak_area_baseline(\@x, \@y, $lo, $hi)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 peak_area_baseline_f32

The C<float> twin of C<peak_area_baseline>. It takes the same arguments.

=head2 peak_area_u

Does the same as `peak_area` and also gives the uncertainty of the area. Call: C<peak_area_u(\@x, \@y, \@std_y, $lo, $hi)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 peak_area_u_f32

The C<float> twin of C<peak_area_u>. It takes the same arguments.

=head2 peak_area_baseline_u

Does the same as `peak_area_baseline` and also gives the uncertainty of the area. Call: C<peak_area_baseline_u(\@x, \@y, \@std_y, $lo, $hi)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 peak_area_baseline_u_f32

The C<float> twin of C<peak_area_baseline_u>. It takes the same arguments.

=head2 peak_resolution

Tells how well two neighbour peaks are separated. Call: C<peak_resolution(\@a, \@b)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 peak_resolution_f32

The C<float> twin of C<peak_resolution>. It takes the same arguments.

=head2 peak_resolution_u

Does the same as `peak_resolution` and also gives the uncertainty of `R`. Call: C<peak_resolution_u(\@a, \@b, \@std_position, \@std_width)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 peak_resolution_u_f32

The C<float> twin of C<peak_resolution_u>. It takes the same arguments.

=head2 noise_std

Measures the noise of a stretch of the curve that holds no peak. Call: C<noise_std(\@y)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 noise_std_f32

The C<float> twin of C<noise_std>. It takes the same arguments.

=head2 peak_snr

Gives the signal-to-noise ratio of a peak. Call: C<peak_snr(\@peak, $noise)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 peak_snr_f32

The C<float> twin of C<peak_snr>. It takes the same arguments.

=head2 peak_snr_u

Does the same as `peak_snr` and also gives the uncertainty of the ratio. Call: C<peak_snr_u(\@peak, $noise, $std_prominence, $std_noise)>. Lists are array references; a peak is a list of ten numbers (index, position, height, fit_height, prominence, left_base, right_base, width, left_x, right_x). Functions with C<_u> return C<[value, std_dev]>. Invalid input throws C<Math::RiceMath::Conv::Error::InvalidInput>.

=head2 peak_snr_u_f32

The C<float> twin of C<peak_snr_u>. It takes the same arguments.

=head1 ERRORS

Catch an exception with C<eval>. Test C<ref $@> and C<< $@->isa('Math::RiceMath::Conv::Error') >>. Each class below inherits from L<Math::RiceMath::Conv::Error>:

C<Math::RiceMath::Conv::Error::InvalidInput>: An argument violates a function's domain, mode rule or buffer length. The C error kind is C<1> (C<invalid_input>).

C<Math::RiceMath::Conv::Error::NoValue>: A required length cannot fit in C<size_t>. The C error kind is C<2> (C<no_value>).

C<Math::RiceMath::Conv::Error::NullPointer>: A required C pointer is null. The C error kind is C<3> (C<null_pointer>). The Perl binding normally supplies the pointers itself.

C<Math::RiceMath::Conv::Error::Panic>: The Rust call panicked. The C error kind is C<4> (C<panic>).

C<Math::RiceMath::Conv::Error::UnknownError>: The C library reports an unknown error. The kind is C<5> (C<unknown_error>).

C<Math::RiceMath::Conv::Error::LibraryNotFound>: The loader cannot find the shared library. An explicit C<RICEMATH_CONV_LIB> path must name an existing file. This error has a message, without C status or detail fields.

The C error objects provide C<status> (the full C code), C<kind> (the low byte), C<kind_name>, C<field> (argument name), and C<reason> (the C explanation). C<position> is the zero-based C argument position when the code includes one. It can differ from the Perl argument position. C<expected>, C<found> and C<index> hold integer detail values when present. C<expected_value> and C<found_value> hold real detail values when present. Absent numeric details are C<undef>. C<message> returns readable text. String use calls C<message>. C<throw(%fields)> constructs and throws an error object. A wrong argument count uses plain C<croak> text. A C<shape> array without exactly two elements also uses plain C<croak> text. FFI loading and conversion failures can also raise Perl errors.

=head1 NUMBER TYPES AND ACCURACY

Inputs are Perl numbers. Samples and real parameters pass as C<double>. Names ending in C<_f32> pass them as C<float>. Lengths, modes, methods, flags, block sizes and iteration counts are whole numbers. Lengths use native C<size_t>; mode, method and flag codes use signed 32-bit integers. The binding does not supply an exact integer convolution or a complex sample type. Numeric strings use Perl and FFI numeric conversion. They do not request exact decimal or arbitrary precision arithmetic. Floating conversion can round a value before the core sees it. Use whole numbers that fit the native integer type for lengths and counts.

Length and method answers are checked for exact equality. Sample results are checked against high-precision and independent reference values. The Rust validation covers 3395 cases, including expected errors. The largest observed error is C<4.050e+00> for C<convolve_auto> with C<f32>. Its unit is C<eps * scale + tiny>, not a percentage. Every reference case meets its stated tolerance. These observations are not a bound for every possible input. For the same converted inputs, the binding returns the Rust core's result bits. See L<https://github.com/ricemath/ricemath-conv/blob/HEAD/docs/perl.md> for accuracy details.

=head1 SEE ALSO

L<Math::RiceMath::Conv::Error>, L<Math::RiceMath::Conv::FFI>, L<Math::RiceMath>, L<https://github.com/ricemath/ricemath-conv/blob/HEAD/docs/perl.md>, L<https://ricemath.com/>.

=head1 SUPPORT

Report faults at L<https://github.com/ricemath/ricemath-conv/issues>. Read the module reference at L<https://metacpan.org/pod/Math::RiceMath::Conv>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>.

=head1 COPYRIGHT AND LICENSE

Copyright (c) 2026 Kevin J. Rice. Licensed under MIT OR Apache-2.0, at your option. See the LICENSE file in this distribution. The author's home page is L<https://justanyone.com>.

=cut
