#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use autodie;
use FindBin qw($RealBin);
use Test2::V0;
use Math::RiceMath::Conv ();

sub check_linear {
    for my $suffix ( q{}, '_f32' ) {
        my $tolerance = $suffix ? 1e-5 : 1e-12;
        for my $name (
            qw(convolve correlate fftconvolve fftcorrelate oaconvolve oacorrelate circular_convolve circular_correlate)
            )
        {
            subtest
                "Given independent errors, when $name$suffix runs, then values retain bits and variances match sums"
                => sub {
                my @x        = ( 1, 2, 3 );
                my @k        = ( 1, 2 );
                my $circular = $name =~ /circular/x;
                my $n        = $circular ? 3 : 4;
                my @out      = (0) x $n;
                my @plain    = @out;
                my @sc       = (0) x 64;
                my $fun      = Math::RiceMath::Conv->can( $name . $suffix );
                my @args     = (
                    \@x, \@k, ( $circular ? () : (0) ),
                    \@out, ( $name =~ /\A(?:fft|oa)/x ? ( \@sc ) : () )
                );
                $fun->(@args);
                @plain = @out;
                my $result = $fun->( @args, { std_dev => 0.125, std_dev_k => 0.25 } );
                my $fmt    = $suffix ? 'f*' : 'd*';
                is pack( $fmt, @out ), pack( $fmt, @plain ), 'ordinary value bits';
                my @v = (0) x $n;

                for my $i ( 0 .. 2 ) {
                    for my $j ( 0 .. 1 ) {
                        my $dest = $i + ( $name =~ /correlate/x ? 1 - $j : $j );
                        $dest = ( $i - $j + 3 ) % 3 if $circular && $name =~ /correlate/x;
                        $dest %= 3 if $circular;
                        $v[$dest]
                            += ( 0.125 * $k[$j] )**2 + ( 0.25 * $x[$i] )**2 + ( 0.125 * 0.25 )**2;
                    }
                }
                for my $i ( 0 .. $n - 1 ) {
                    ok abs( $result->{std_dev}[$i]**2 - $v[$i] ) < $tolerance, 'direct variance';
                }
                $result = $fun->( @args, { std_dev => 0 } );
                is $result->{std_dev}, [ (0) x $n ], 'zero uncertainties';
                for my $bad ( [-1], [ 0, 0 ], ['Inf'], ['NaN'] ) {
                    my $err = dies { $fun->( @args, { std_dev => $bad } ) };
                    isa_ok $err, ['Math::RiceMath::Conv::Error::InvalidInput'];
                    is $err->field, 'std_dev', 'invalid uncertainty names field';
                }
                };
        }
    }
    return;
}
check_linear();
subtest 'Given signed integer samples, when exact convolution runs, then both output words agree' =>
    sub {
    my ( @lo, @hi, @scratch );
    @lo      = (0) x 3;
    @hi      = @lo;
    @scratch = (0) x Math::RiceMath::Conv::exact_scratch_len( 2, 2 );
    is Math::RiceMath::Conv::convolve_exact( [ 1, -2 ], [ 3, 4 ], \@scratch, \@lo, \@hi ), 3,
        'count';
    is \@hi, [ 0, -1,                   -1 ],                   'signed high words';
    is \@lo, [ 3, 18446744073709551614, 18446744073709551608 ], 'unsigned low words';
    };

sub check_fixture_replay {
    subtest
        'Given repository fixtures, when zero-uncertainty calls replay them, then value bits agree'
        => sub {
        plan( skip_all => 'repository fixtures required' )
            if !-f "$RealBin/../../tests/fixtures/values.tsv";
        open my $fh, '<', "$RealBin/../../tests/fixtures/values.tsv";
        my @lines = <$fh>;
        close $fh;
        my $checks    = 0;
        my %supported = map { $_ => 1 }
            qw(convolve correlate fftconvolve fftcorrelate oaconvolve oacorrelate circular_convolve circular_correlate);
        for my $line (@lines) {
            next if $line =~ /\A[#]/x;
            chomp $line;
            my ( $fn, undef, $kind, $mode, undef, $xs, $ks, $nout, $error ) = split /\t/x, $line;
            next if $kind ne 'r' || $error ne q{-} || $nout > 128;
            next if !$supported{$fn};
            my @x = split /,/x, $xs;
            my @k = split /,/x, $ks;
            next if grep { !/\A[-+0-9.eE]+\z/x || abs($_) > 1e100 } ( @x, @k );
            my @out   = (0) x $nout;
            my @sc    = (0) x 4096;
            my %modes = ( full => 0, same => 1, valid => 2 );
            my @args  = (
                \@x, \@k, ( $fn =~ /circular/x ? () : ( $modes{$mode} ) ),
                \@out, ( $fn =~ /\A(?:fft|oa)/x ? ( \@sc ) : () )
            );
            my $f = Math::RiceMath::Conv->can($fn);
            $f->(@args);
            my $bits   = pack 'd*', @out;
            my $result = $f->( @args, { std_dev => 0 } );
            is pack( 'd*', @out ), $bits,           "$fn fixture bits";
            is $result->{std_dev}, [ (0) x $nout ], "$fn fixture zero uncertainty";
            $checks++;
        }
        ok $checks > 100, 'many repository fixtures replayed';
        };
    return;
}
check_fixture_replay();
subtest 'Given inverse data, when uncertainty variants run, then value bits agree' => sub {
    my @k     = map { exp( -( $_ - 2 )**2 / 2 ) } 0 .. 4;
    my $total = 0;
    $total += $_     for @k;
    $_     /= $total for @k;
    my @signal = map { ( $_ >= 20 && $_ < 30 ? 1 : 0 ) + 0.5 * sin( 0.2 * $_ ) } 0 .. 63;
    my @y;
    for my $i ( 0 .. 63 ) {
        my $v = 0;
        $v += $k[$_] * $signal[ ( $i + 64 - $_ ) % 64 ] for 0 .. 4;
        push @y, $v + 0.02 * sin( 2.9 * $i * $i );
    }
    for my $suffix ( q{}, '_f32' ) {
        for my $name (qw(wiener_deconvolve wiener_deconvolve_nsr tikhonov_gcv tikhonov_lcurve)) {
            my @out     = (0) x 64;
            my @scratch = (0) x 160;
            my @args    = ( \@y, \@k );
            push @args, 100             if $name eq 'wiener_deconvolve';
            push @args, [ (0.01) x 64 ] if $name eq 'wiener_deconvolve_nsr';
            push @args, 0.01            if $name eq 'tikhonov_gcv';
            push @args, \@out           if $name =~ /wiener/x;
            push @args, \@scratch;
            push @args, \@out if $name eq 'tikhonov_lcurve';
            my $f      = Math::RiceMath::Conv->can( $name . $suffix );
            my $plain  = $f->(@args);
            my @values = @out;
            my $result = $f->( @args, { std_dev => 0.1 } );
            my $fmt    = $suffix ? 'f*' : 'd*';
            is pack( $fmt, @out ), pack( $fmt, @values ), "$name$suffix value bits";
            is pack( $fmt, $name eq 'tikhonov_gcv' ? $result->{value} : $result->{result} ),
                pack( $fmt, $plain ), 'scalar bits';
            my $error = dies { $f->( @args, { std_dev => [-1] } ) };
            is $error->field, 'std_dev', 'inverse uncertainty error field';
            my @errors
                = ref( $result->{std_dev} ) ? @{ $result->{std_dev} } : ( $result->{std_dev} );
            ok !scalar( grep { $_ < 0 } @errors ), 'nonnegative uncertainties';
        }
    }
};

sub check_volume {
    subtest 'Given a volume, when new transforms run, then they match a one-dimensional lane' =>
        sub {
        for my $suffix ( q{}, '_f32' ) {
            my $f   = Math::RiceMath::Conv->can( 'convolve_3d' . $suffix );
            my @out = (0) x 4;
            $f->( [ 1, 2, 3 ], [ 1, 1, 3 ], [ 1, 2 ], [ 1, 1, 2 ], 0, \@out );
            is \@out, [ 1, 4, 7, 6 ], 'volume values';
            my $r = $f->(
                [ 1, 2, 3 ],
                [ 1, 1, 3 ],
                [ 1, 2 ],
                [ 1, 1, 2 ],
                0, \@out, { std_dev => 0.125 }
            );
            is $r->{value}, [ 1, 4, 7, 6 ], 'uncertain volume values';
            my $len = Math::RiceMath::Conv->can( 'output_len_3d' . $suffix );
            is $len->( [ 1, 1, 3 ], [ 1, 1, 2 ], 0 ), 4, 'volume output helper';
        }
        };

    return;
}
check_volume();
subtest
    'Given metadata and dimensions, when helper functions run, then results agree with the header'
    => sub {
    is Math::RiceMath::Conv::error_kind(257),      1,               'error kind';
    is Math::RiceMath::Conv::error_kind_name(257), 'invalid_input', 'kind text';
    like Math::RiceMath::Conv::version(), qr/\A[0-9]+[.][0-9]+[.][0-9]+\z/x, 'version';
    for my $suffix ( q{}, '_f32' ) {
        my $f = Math::RiceMath::Conv->can( 'u_work_len' . $suffix );
        is $f->( 3, 2, 0 ), 14, 'uncertainty work length';
        $f = Math::RiceMath::Conv->can( 'u3_work_len' . $suffix );
        is $f->( [ 1, 1, 3 ], [ 1, 1, 2 ], 0 ), 14, 'volume uncertainty work length';
        $f = Math::RiceMath::Conv->can( 'circular_convolve_3d' . $suffix );
        my @out = (0) x 3;
        is $f->( [ 1, 2, 3 ], [ 1, 1, 3 ], [ 1, 2 ], [ 1, 1, 2 ], \@out ), 3,
            'circular volume count';
        is \@out, [ 7, 4, 7 ], 'circular volume values';
    }
    };
done_testing;
