#!/usr/bin/env perl
use 5.020;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::Conv ();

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
                    $v[$dest] += ( 0.125 * $k[$j] )**2 + ( 0.25 * $x[$i] )**2 + ( 0.125 * 0.25 )**2;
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
done_testing;
