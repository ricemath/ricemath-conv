#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;
use autodie;
use Test2::V0;
use FindBin qw($RealBin);

BEGIN {
    my $loaded = eval { require Math::RiceMath::Conv; 1 };
    skip_all('Math::RiceMath::Conv cannot load (FFI::Platypus or the C library is missing)')
        if !$loaded;
}
use Math::RiceMath::Conv qw(
    upfirdn_len resample_poly_len kaiser_filter_len savgol_coeffs_work_len
    savgol_filter_work_len gaussian_kernel_len upfirdn upfirdn_u kaiser_lowpass resample_poly
    resample_poly_u resample_poly_kaiser resample_fourier resample_fourier_u savgol_coeffs
    savgol_filter savgol_filter_u gaussian_kernel gaussian_filter_1d gaussian_filter_1d_u
    gaussian_filter_2d gaussian_filter_3d upfirdn_f32 savgol_coeffs_f32 savgol_filter_f32
    gaussian_kernel_f32 gaussian_filter_1d_f32 resample_poly_f32 resample_fourier_f32
);

my $dir = $ENV{RICEMATH_CONV_DATA} // "$RealBin/../../tests/data";
skip_all('repository tests/data required') if !-f "$dir/resample.tsv";

sub table {
    my ($file) = @_;
    open my $in, '<', "$dir/$file";
    my %rows;
    while ( my $line = <$in> ) {
        chomp $line;
        next if $line =~ /\A\#/x;
        my @c = split /\t/x, $line;
        push @{ $rows{ $c[0] } }, \@c;
    }
    close $in;
    return \%rows;
}

sub list { my ($t) = @_; return $t eq q{-} ? () : split /,/x, $t; }

sub near {
    my ( $got, $want, $tol, $what ) = @_;
    my @want = @{$want};
    my $bad  = scalar @{$got} == scalar @want ? 0 : 1;
    for my $i ( 0 .. $#want ) {
        $bad++ if !defined $got->[$i] || abs( $got->[$i] - $want[$i] ) > $tol;
    }
    return ok !$bad, $what;
}

my $res  = table('resample.tsv');
my $smo  = table('smoothing.tsv');
my %edge = ( reflect => 0, nearest => 1, constant => 2, periodic => 3 );

sub replay_1 {
    for my $c ( @{ $res->{upfirdn_len} } ) {
        my ( $nx, $nh ) = list( $c->[4] );
        is upfirdn_len( $nx, $nh, $c->[2], $c->[3] ), 0 + $c->[7], $c->[1];
    }
    for my $c ( @{ $res->{resample_poly_len} } ) {
        is resample_poly_len( $c->[4], $c->[2], $c->[3] ), 0 + $c->[7], $c->[1];
    }
    for my $c ( @{ $res->{kaiser_filter_len} } ) {
        is kaiser_filter_len( $c->[2], $c->[3], $c->[4] ), 0 + $c->[7], $c->[1];
    }
    return 1;
}

subtest 'Given resample.tsv, when upfirdn and resample_poly run, then they equal the reference' =>
    sub {
    for my $c ( @{ $res->{upfirdn} } ) {
        my @e   = list( $c->[7] );
        my @out = (0) x @e;
        is upfirdn( [ list $c->[5] ], [ list $c->[6] ], $c->[2], $c->[3], \@out ), scalar @e,
            $c->[1];
        near( \@out, \@e, 1e-15, "upfirdn $c->[1]" );
        my @o32 = (0) x @e;
        upfirdn_f32( [ list $c->[5] ], [ list $c->[6] ], $c->[2], $c->[3], \@o32 );
        near( \@o32, \@e, 1e-5 * $c->[8], "upfirdn f32 $c->[1]" );
    }
    for my $c ( @{ $res->{upfirdn_u} } ) {
        my @e = list( $c->[7] );
        my ( @out, @std ) = ( (0) x @e );
        @std = (0) x @e;
        upfirdn_u(
            [ list $c->[5] ],
            [ list $c->[6] ],
            $c->[2], $c->[3], [ list $c->[4] ],
            \@out,   \@std
        );
        near( \@std, \@e, 1e-14, "upfirdn_u $c->[1]" );
    }
    for my $c ( @{ $res->{resample_poly} } ) {
        my @e   = list( $c->[7] );
        my @out = (0) x @e;
        resample_poly( [ list $c->[5] ], $c->[2], $c->[3], [ list $c->[6] ], \@out );
        near( \@out, \@e, 1e-13 * $c->[8], "resample_poly $c->[1]" );
        my @o32 = (0) x @e;
        resample_poly_f32( [ list $c->[5] ], $c->[2], $c->[3], [ list $c->[6] ], \@o32 );
        near( \@o32, \@e, 1e-4 * $c->[8], "resample_poly f32 $c->[1]" );
    }
    for my $c ( @{ $res->{resample_poly_u} } ) {
        my @e = list( $c->[7] );
        my ( @out, @std ) = ( (0) x @e );
        @std = (0) x @e;
        resample_poly_u(
            [ list $c->[5] ],
            $c->[2], $c->[3],
            [ list $c->[6] ],
            [ list $c->[4] ],
            \@out, \@std
        );
        near( \@std, \@e, 1e-13, "resample_poly_u $c->[1]" );
    }
    };

subtest
    'Given resample.tsv, when Kaiser and Fourier functions run, then they equal the reference' =>
    sub {
    for my $c ( @{ $res->{kaiser_lowpass} } ) {
        my @e = list( $c->[7] );
        my ( $half, $beta ) = list( $c->[4] );
        my @h = (0) x @e;
        is kaiser_lowpass( $c->[2], $c->[3], $half, $beta, \@h ), scalar @e, $c->[1];
        near( \@h, \@e, 1e-14, "kaiser_lowpass $c->[1]" );
    }
    for my $c ( @{ $res->{resample_poly_kaiser} } ) {
        my @e = list( $c->[7] );
        my ( $half, $beta ) = list( $c->[4] );
        my @out    = (0) x @e;
        my @filter = (0) x kaiser_filter_len( $c->[2], $c->[3], $half );
        resample_poly_kaiser( [ list $c->[5] ], $c->[2], $c->[3], $half, $beta, \@out, \@filter );
        near( \@out, \@e, 1e-13 * $c->[8], "resample_poly_kaiser $c->[1]" );
    }
    for my $c ( @{ $res->{resample_fourier} } ) {
        my @e   = list( $c->[7] );
        my @out = (0) x @e;
        resample_fourier( [ list $c->[5] ], \@out );
        near( \@out, \@e, 1e-13 * ( $c->[8] > 1 ? $c->[8] : 1 ), "resample_fourier $c->[1]" );
        my @o32 = (0) x @e;
        resample_fourier_f32( [ list $c->[5] ], \@o32 );
        near( \@o32, \@e, 1e-4 * ( $c->[8] > 1 ? $c->[8] : 1 ), "resample_fourier f32 $c->[1]" );
    }
    for my $c ( @{ $res->{resample_fourier_u} } ) {
        my @e = list( $c->[7] );
        my ( @out, @std ) = ( (0) x @e );
        @std = (0) x @e;
        resample_fourier_u( [ list $c->[5] ], [ list $c->[4] ], \@out, \@std );
        near( \@std, \@e, 1e-13, "resample_fourier_u $c->[1]" );
    }
    };

subtest 'Given smoothing.tsv, when Savitzky-Golay functions run, then they equal the reference' =>
    sub {
    for my $c ( @{ $smo->{savgol_coeffs} } ) {
        my @e    = list( $c->[9] );
        my @out  = (0) x @e;
        my @work = (0) x 64;
        savgol_coeffs( $c->[2], $c->[3], $c->[4], $c->[5], \@out, \@work );
        near( \@out, \@e, 1e-13, "savgol_coeffs $c->[1]" );
        my @o32 = (0) x @e;
        savgol_coeffs_f32( $c->[2], $c->[3], $c->[4], $c->[5], \@o32, \@work );
        near( \@o32, \@e, 1e-5, "savgol_coeffs f32 $c->[1]" );
    }
    for my $c ( @{ $smo->{savgol_coeffs_work_len} } ) {
        is savgol_coeffs_work_len( $c->[2], $c->[3] ), 0 + $c->[9], $c->[1];
    }
    for my $c ( @{ $smo->{savgol_filter_work_len} } ) {
        is savgol_filter_work_len( $c->[2], $c->[3] ), 0 + $c->[9], $c->[1];
    }
    for my $c ( @{ $smo->{savgol_filter} } ) {
        my @x    = list( $c->[7] );
        my @e    = list( $c->[9] );
        my @out  = (0) x @x;
        my @work = (0) x 64;
        savgol_filter( \@x, $c->[2], $c->[3], $c->[4], $c->[5], $edge{ $c->[6] }, 0, \@out,
            \@work );
        near( \@out, \@e, 1e-12, "savgol_filter $c->[1]" );
        my @o32 = (0) x @x;
        savgol_filter_f32( \@x, $c->[2], $c->[3], $c->[4], $c->[5], $edge{ $c->[6] },
            0, \@o32, \@work );
        near( \@o32, \@e, 1e-4, "savgol_filter f32 $c->[1]" );
    }
    for my $c ( @{ $smo->{savgol_filter_u} } ) {
        my @x = list( $c->[7] );
        my ( @out, @std ) = ( (0) x @x );
        @std = (0) x @x;
        my @work = (0) x 64;
        savgol_filter_u(
            \@x, $c->[2],          $c->[3], $c->[4], $c->[5], $edge{ $c->[6] },
            0,   [ list $c->[8] ], \@out,   \@std,   \@work
        );
        near( \@std, [ list $c->[9] ], 1e-13, "savgol_filter_u $c->[1]" );
    }
    };

sub replay_2 {
    for my $c ( @{ $smo->{gaussian_kernel} } ) {
        my @e = list( $c->[9] );
        my @k = (0) x @e;
        is gaussian_kernel( $c->[2], $c->[3], $c->[4], \@k ), scalar @e, $c->[1];
        near( \@k, \@e, 1e-14, "gaussian_kernel $c->[1]" );
        my @k32 = (0) x @e;
        gaussian_kernel_f32( $c->[2], $c->[3], $c->[4], \@k32 );
        near( \@k32, \@e, 1e-5, "gaussian_kernel f32 $c->[1]" );
    }
    for my $c ( @{ $smo->{gaussian_kernel_len} } ) {
        is gaussian_kernel_len( $c->[2], $c->[4] ), 0 + $c->[9], $c->[1];
    }
    for my $c ( @{ $smo->{gaussian_filter_1d} } ) {
        my @x = list( $c->[7] );
        my ( @out, @k ) = ( (0) x @x );
        @k = (0) x 64;
        gaussian_filter_1d( \@x, $c->[2], $c->[3], $c->[4], $edge{ $c->[6] }, 0, \@k, \@out );
        near( \@out, [ list $c->[9] ], 1e-13, "gaussian_filter_1d $c->[1]" );
        my @o32 = (0) x @x;
        gaussian_filter_1d_f32( \@x, $c->[2], $c->[3], $c->[4], $edge{ $c->[6] }, 0, \@k, \@o32 );
        near( \@o32, [ list $c->[9] ], 1e-4, "gaussian_filter_1d f32 $c->[1]" );
    }
    for my $c ( @{ $smo->{gaussian_filter_1d_u} } ) {
        my @x = list( $c->[7] );
        my ( @out, @std, @k ) = ( (0) x @x );
        @std = (0) x @x;
        @k   = (0) x 64;
        gaussian_filter_1d_u(
            \@x, $c->[2], $c->[3], $c->[4], $edge{ $c->[6] }, 0,
            [ list $c->[8] ], \@k, \@out, \@std
        );
        near( \@std, [ list $c->[9] ], 1e-13, "gaussian_filter_1d_u $c->[1]" );
    }
    my $seen = 0;
    for my $c ( @{ $smo->{gaussian_filter_2d} }, @{ $smo->{gaussian_filter_3d} } ) {
        my ( $shape, $sigma, $order, $truncate ) = split /\|/x, $c->[8];
        my @shape = list($shape);
        my @x     = list( $c->[7] );
        my ( @out, @k, @work ) = ( (0) x @x );
        @k    = (0) x 32;
        @work = (0) x @x;
        my $f = @shape == 2 ? \&gaussian_filter_2d : \&gaussian_filter_3d;
        $f->(
            \@x, \@shape,
            [ list $sigma ],
            [ list $order ],
            $truncate, $edge{ $c->[6] },
            0, \@k, \@work, \@out
        );
        near( \@out, [ list $c->[9] ], 1e-13, "gaussian_filter_nd $c->[1]" );
        $seen++;
    }
    is $seen, 6, 'six 2-D and 3-D rows';
    return 1;
}

subtest
    'Given invalid input, when a resampling or smoothing function runs, then it throws InvalidInput'
    => sub {
    my $class = 'Math::RiceMath::Conv::Error::InvalidInput';
    my @out   = (0) x 4;
    isa_ok dies { upfirdn( [ 1, 2 ], [1], 0, 1, \@out ) },            [$class], 'up of zero';
    isa_ok dies { upfirdn( [], [1], 1, 1, \@out ) },                  [$class], 'empty x';
    isa_ok dies { resample_poly_len( 4, 1, 0 ) },                     [$class], 'down of zero';
    isa_ok dies { savgol_coeffs( 4, 2, 0, 1, \@out, [ (0) x 64 ] ) }, [$class], 'even window';
    isa_ok dies { gaussian_kernel( -1, 0, 4, [ (0) x 9 ] ) },         [$class], 'negative sigma';
    isa_ok dies { gaussian_filter_1d( [ 1, 2, 3 ], 1, 0, 4, 99, 0, [ (0) x 9 ], [ (0) x 3 ] ) },
        [$class], 'unknown edge';
    like dies { gaussian_filter_2d( [ (1) x 6 ], [3], [ 1, 1 ], [ 0, 0 ], 4, 0, 0, [], [], [] ) },
        qr/2\ values/x, 'shape with one value';
    like dies { upfirdn_len( 1, 1, 1 ) }, qr/takes\ 4\ arguments/x, 'wrong argument count';
    };

subtest 'Given resample.tsv, when the length helpers run, then they equal the reference' =>
    \&replay_1;
subtest 'Given smoothing.tsv, when Gaussian functions run, then they equal the reference' =>
    \&replay_2;

done_testing;
