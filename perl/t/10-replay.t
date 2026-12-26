#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay ();

if ( !-e "$Bin/../../.git" && !( $ENV{RICEMATH_CONV_RESULTS} // q{} ) ) {
    plan( skip_all => 'repository checkout or RICEMATH_CONV_RESULTS required' );
}

my ( $rows, $end ) = Replay::read_results();
my ( %seen, @differences );
my $count = 0;
ok scalar @{$rows} > 0, 'Given native results, then at least one R line exists';
for my $row ( @{$rows} ) {
    $seen{"$row->{type} $row->{name}"}++;
    my $difference = Replay::compare_call($row);
    if ( defined $difference ) {
        $count++;
        push @differences, $difference if @differences < 10;
    }
}
note $_ for @differences;
note scalar @{$rows} . " replayed R lines; $count differences; END $end";
is $count,          0,    'Given native R lines, when replayed, then status, bits and detail match';
is scalar @{$rows}, $end, 'Given native results, when counted, then R count equals END';
my @names   = Replay::function_names();
my %exports = map { s/_f32\z//xr => 1 } @Math::RiceMath::Conv::EXPORT_OK;

# Additional C functions have fixture, variance and bit checks in 04-uncertainty.t;
# the original Rust serialized replay still covers every one of its functions.
my @expanded = qw(circular_convolve_3d circular_convolve_u circular_correlate_u
    convolve_3d convolve_3d_u convolve_exact convolve_u correlate_u error_kind
    error_kind_name exact_scratch_len fftconvolve_u fftcorrelate_u oaconvolve_u
    oacorrelate_u output_len_3d tikhonov_gcv_u tikhonov_lcurve tikhonov_lcurve_u
    u3_work_len u_work_len version wiener_deconvolve_nsr_u wiener_deconvolve_u
    upfirdn_len upfirdn upfirdn_u resample_poly_len kaiser_filter_len kaiser_lowpass resample_poly resample_poly_u
    resample_poly_kaiser resample_fourier resample_fourier_u savgol_coeffs_work_len savgol_filter_work_len savgol_coeffs savgol_filter savgol_filter_u
    gaussian_kernel_len gaussian_kernel gaussian_filter_1d gaussian_filter_1d_u gaussian_filter_2d gaussian_filter_3d
    baseline_asls_work_len baseline_two_ranges baseline_polynomial baseline_asls baseline_blank
    baseline_blank_u find_peaks_work_len find_peaks peak_area peak_area_baseline peak_area_u
    peak_area_baseline_u peak_resolution peak_resolution_u noise_std peak_snr peak_snr_u);
is [ sort @names, @expanded ], [ sort keys %exports ],
    'Given public exports, then every function has a replay or expanded check';

for my $name (@names) {
    ok $seen{"f64 $name"}, "Given results, then $name has a replay line";
    next if $name =~ /_len\z/x || $name eq 'method_cost' || $name eq 'choose_method';
    ok $seen{"f32 $name"}, "Given float results, then f32 $name has a replay line";
}

# Mutate expectations from a generated row to prove each comparison is effective.
for my $field (qw(status detail results)) {
    my %row = %{ $rows->[0] };
    $row{$field} = $field eq 'status' ? $row{$field} + 1 : 'different';
    ok defined Replay::compare_call( \%row ),
        "Given a changed $field, when replayed, then a difference is reported";
}
{
    local $ENV{RICEMATH_CONV_RESULTS} = undef;
    like dies { Replay::read_results() }, qr/RICEMATH_CONV_RESULTS/x,
        'Given the variable unset, when reading results, then it fails naming the variable';
}

done_testing;
