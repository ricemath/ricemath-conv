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
    baseline_asls baseline_asls_work_len baseline_blank baseline_blank_u baseline_polynomial
    baseline_two_ranges find_peaks find_peaks_work_len noise_std peak_area peak_area_baseline
    peak_area_u peak_area_baseline_u peak_resolution peak_resolution_u peak_snr peak_snr_u
    baseline_blank_f32 noise_std_f32 peak_area_f32 peak_snr_f32 find_peaks_f32
);

my $dir = $ENV{RICEMATH_CONV_DATA} // "$RealBin/../../tests/data";
skip_all('repository tests/data required') if !-f "$dir/baseline.tsv" || !-f "$dir/peaks.tsv";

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

sub list {
    my ($text) = @_;
    return [ map { $_ + 0 } split /,/x, $text // q{} ];
}

sub near {
    my ( $got, $want, $tol, $what ) = @_;
    my $ok = @{$got} == @{$want};
    for my $i ( 0 .. $#{$want} ) {
        $ok &&= abs( $got->[$i] - $want->[$i] ) <= $tol * ( 1 + abs $want->[$i] );
    }
    return ok( $ok, $what );
}

my $base  = table('baseline.tsv');
my $peaks = table('peaks.tsv');

for my $r ( @{ $base->{baseline_two_ranges} } ) {
    my ( $x, $y, $want ) = map { list( $r->[$_] ) } 6 .. 8;
    my ( @b, @c ) = ( (0) x @{$x} );
    @c = @b;
    my $n = baseline_two_ranges( $x, $y, [ @{$r}[ 2, 3 ] ], [ @{$r}[ 4, 5 ] ], \@b, \@c );
    is $n, scalar @{$x}, "Given $r->[1], when two ranges run, then the count is the sample count";
    near( \@b, $want, 1e-12,
        "Given $r->[1], when two ranges run, then the baseline equals the reference" );
}
for my $r ( @{ $base->{baseline_polynomial} } ) {
    my ( $x, $y, $want ) = map { list( $r->[$_] ) } 6 .. 8;
    my ( @b, @c ) = ( (0) x @{$x} );
    @c = @b;
    baseline_polynomial( $x, $y, $r->[2], $r->[3], \@b, \@c );
    near( \@b, $want, 1e-8,
        "Given $r->[1], when the polynomial runs, then the baseline equals the reference" );
}
for my $r ( @{ $base->{baseline_asls} } ) {
    my ( $y, $want ) = map { list( $r->[$_] ) } 7, 8;
    my ( @b, @c ) = ( (0) x @{$y} );
    @c = @b;
    my @w  = (0) x ( 6 * @{$y} );
    my $it = baseline_asls( $y, @{$r}[ 2 .. 5 ], \@b, \@c, \@w );
    ok $it >= 2, "Given $r->[1], when asls runs, then it reports solves";
    near( \@b, $want, 1e-8,
        "Given $r->[1], when asls runs, then the baseline equals the reference" );
}
for my $r ( @{ $base->{baseline_blank} } ) {
    my ( $blank, $y, $want ) = map { list( $r->[$_] ) } 6 .. 8;
    my ( @b, @c ) = ( (0) x @{$y} );
    @c = @b;
    baseline_blank( $y, $blank, $r->[2], \@b, \@c );
    near( \@c, $want, 1e-12,
        "Given $r->[1], when the blank runs, then the corrected curve equals the reference" );
}
for my $r ( @{ $base->{baseline_blank_u} } ) {
    my ( $blank, $y, $want ) = map { list( $r->[$_] ) } 6 .. 8;
    my ( @b,     @c, @s )    = ( (0) x @{$y} );
    @c = @s = @b;
    baseline_blank_u( $y, $blank, $r->[2], [ $r->[3] ], [ $r->[4] ], \@b, \@c, \@s );
    near( \@s, $want, 1e-12,
        "Given $r->[1], when blank_u runs, then the uncertainty equals the reference" );
}

is baseline_asls_work_len(5), 30, 'Given 5 samples, when the asls work length runs, then it is 30';
'Given 9 samples, when the work length runs, then it is stable';
for my $r ( @{ $peaks->{find_peaks_work_len} } ) {
    is find_peaks_work_len( $r->[2] + 0 ), ( list( $r->[8] ) )->[0],
        "Given $r->[1], when the work length runs, then it equals the reference";
}
for my $r ( grep { $_->[1] ne 'gauss' } @{ $peaks->{find_peaks} } ) {
    my ( $x, $y, $want ) = map { list( $r->[$_] ) } 6 .. 8;
    my @limits = ( $r->[5] + 0, $r->[3] + 0, $r->[4] + 0, 'nan' + 0, $r->[2] + 0 );
    my @found  = (undef) x @{$x};
    my @work   = (0) x find_peaks_work_len( scalar @{$x} );
    my $n      = find_peaks( $x, $y, \@limits, \@found, \@work );
    is $n, scalar @{$want} / 10,
        "Given $r->[1], when peaks are found, then the count equals the reference";
    near( [ map { @{$_} } @found ],
        $want, 1e-12, "Given $r->[1], when peaks are found, then the records equal the reference" );
}
for my $name (qw(peak_area peak_area_baseline)) {
    for my $r ( @{ $peaks->{$name} } ) {
        my ( $x, $y, $want ) = map { list( $r->[$_] ) } 6 .. 8;
        my $got
            = $name eq 'peak_area'
            ? peak_area( $x, $y, @{$r}[ 2, 3 ] )
            : peak_area_baseline( $x, $y, @{$r}[ 2, 3 ] );
        near( [$got], $want, 1e-12,
            "Given $r->[1], when $name runs, then the area equals the reference" );
    }
    for my $r ( @{ $peaks->{ $name . '_u' } } ) {
        my ( $x, $y, $want ) = map { list( $r->[$_] ) } 6 .. 8;
        my $f   = Math::RiceMath::Conv->can( $name . '_u' );
        my $got = $f->( $x, $y, [ ( $r->[4] + 0 ) x @{$y} ], @{$r}[ 2, 3 ] );
        near( $got, $want, 1e-12,
            "Given $r->[1], when ${name}_u runs, then value and uncertainty equal the reference" );
    }
}

sub peak {
    my ( $position, $width ) = @_;
    return [ 0, $position, 0, 0, 0, 0, 0, $width, 0, 0 ];
}
for my $r ( @{ $peaks->{peak_resolution} } ) {
    my $got = peak_resolution( peak( @{$r}[ 2, 3 ] ), peak( @{$r}[ 4, 5 ] ) );
    near( [$got], list( $r->[8] ),
        1e-12, "Given $r->[1], when the resolution runs, then it equals the reference" );
}
for my $r ( @{ $peaks->{peak_resolution_u} } ) {
    my $got = peak_resolution_u(
        peak( @{$r}[ 2, 3 ] ),
        peak( @{$r}[ 4, 5 ] ),
        list( $r->[6] ),
        list( $r->[7] )
    );
    near( $got, list( $r->[8] ),
        1e-12, "Given $r->[1], when resolution_u runs, then it equals the reference" );
}
for my $r ( @{ $peaks->{noise_std} } ) {
    near(
        [ noise_std( list( $r->[7] ) ) ],
        list( $r->[8] ),
        1e-12, "Given $r->[1], when the noise runs, then it equals the reference"
    );
}
for my $r ( @{ $peaks->{peak_snr} } ) {
    my $got = peak_snr( [ 0, 0, 0, 0, $r->[2], 0, 0, 0, 0, 0 ], $r->[3] );
    near( [$got], list( $r->[8] ),
        1e-12, "Given $r->[1], when the ratio runs, then it equals the reference" );
}
for my $r ( @{ $peaks->{peak_snr_u} } ) {
    my $got = peak_snr_u( [ 0, 0, 0, 0, $r->[2], 0, 0, 0, 0, 0 ], @{$r}[ 3, 4, 5 ] );
    near( $got, list( $r->[8] ),
        1e-12, "Given $r->[1], when snr_u runs, then it equals the reference" );
}

# One invalid input for each function.
my @y   = ( 1, 2, 3 );
my @o   = ( 0, 0, 0 );
my $bad = sub {
    my ( $code, $what ) = @_;
    ok dies { $code->() }, $what;
};
$bad->(
    sub { baseline_two_ranges( [ 0, 1, 2 ], \@y, [ 2, 1 ], [ 3, 4 ], [@o], [@o] ) },
    'two_ranges rejects a reversed range'
);
$bad->(
    sub { baseline_polynomial( [ 0, 1, 2 ], \@y, 9, 0, [@o], [@o] ) },
    'polynomial rejects degree 9'
);
$bad->(
    sub { baseline_asls( \@y, -1, 0.01, 10, 1e-6, [@o], [@o], [ (0) x 18 ] ) },
    'asls rejects a negative lambda'
);
$bad->( sub { baseline_blank( \@y, [ 1, 2 ], 1, [@o], [@o] ) }, 'blank rejects a short blank' );
$bad->(
    sub {
        find_peaks(
            [ 0, 1,         2 ],
            [ 0, 'nan' + 0, 0 ],
            [ ( 'nan' + 0 ) x 4, 0.5 ],
            [ (undef) x 3 ],
            [ (0) x 12 ]
        );
    },
    'find_peaks rejects NaN'
);
$bad->( sub { peak_area( [ 0, 1, 2 ], \@y, 5, 1 ) }, 'peak_area rejects lo above hi' );
$bad->(
    sub { peak_area_baseline( [ 0, 1, 2 ], \@y, 5, 1 ) },
    'peak_area_baseline rejects lo above hi'
);
$bad->(
    sub { peak_resolution( peak( 1, 0 ), peak( 2, 0 ) ) },
    'peak_resolution rejects zero widths'
);
$bad->( sub { noise_std( [1] ) }, 'noise_std rejects one sample' );
$bad->( sub { peak_snr( [ 0, 0, 0, 0, 1, 0, 0, 0, 0, 0 ], 0 ) }, 'peak_snr rejects zero noise' );
$bad->( sub { peak_snr( [ 0, 0, 0 ], 1 ) }, 'peak_snr rejects a short peak' );

# The f32 twins work too.
my @b = (0) x 3;
my @c = (0) x 3;
baseline_blank_f32( [ 1, 2, 3 ], [ 1, 1, 1 ], 1, \@b, \@c );
is \@c, [ 0, 1, 2 ],
    'Given f32 inputs, when baseline_blank_f32 runs, then the corrected curve is exact';
is peak_area_f32( [ 0, 1, 2 ], [ 1, 1, 1 ], 0, 2 ), 2,
    'Given f32 inputs, when peak_area_f32 runs, then the area is 2';
ok noise_std_f32( [ 1, 2, 3, 4 ] ) > 0,
    'Given f32 inputs, when noise_std_f32 runs, then it is positive';
is peak_snr_f32( [ 0, 0, 0, 0, 6, 0, 0, 0, 0, 0 ], 2 ), 3,
    'Given f32 inputs, when peak_snr_f32 runs, then it is 3';
my @fp = (undef) x 3;
my $fn = find_peaks_f32( [ 0, 1, 2 ], [ 0, 1, 0 ], [ ( 'nan' + 0 ) x 4, 0.5 ], \@fp, [ (0) x 12 ] );
is $fn, 1, 'Given f32 inputs, when find_peaks_f32 runs, then one peak is found';

done_testing;
