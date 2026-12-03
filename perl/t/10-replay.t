#!/usr/bin/env perl

use 5.020;
use strict;
use warnings;
use Test2::V0;
use FindBin qw($Bin);
use lib "$Bin/lib";
use Replay ();

my ( $rows, $end ) = Replay::read_results();
my ( %seen, @differences );
my $count = 0;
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
for my $type (qw(f64 f32)) {
    for my $name ( Replay::function_names() ) {
        ok $seen{"$type $name"}, "Given results, then $type $name has a replay line";
    }
}
{
    local $ENV{RICEMATH_CONV_RESULTS};
    like dies { Replay::read_results() }, qr/RICEMATH_CONV_RESULTS/x,
        'Given the variable unset, when reading results, then it fails naming the variable';
}

done_testing;
