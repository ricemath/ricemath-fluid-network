package main;
use strict;
use warnings;
use Test2::V0;
use Carp                         qw(croak);
use FindBin                      ();
use Math::RiceMath::FluidNetwork ();

plan skip_all => 'native library not found'
    if !eval { Math::RiceMath::FluidNetwork::library_path(); 1 };

my $data_path = "$FindBin::Bin/../../tests/data/eps_curve.tsv";
plan skip_all => 'repository checkout required' if !-f $data_path;

my $pm = 'Math::RiceMath::FluidNetwork';
sub fn { my ($name) = @_; return $pm->can($name) || croak "missing $name"; }

# Reference rows are read in place; the tolerance is the one of tests/eps_curve.rs.
sub rows {
    open my $in, '<', $data_path or croak "$data_path: $!";
    my @lines = grep { !/\A\#/msx } <$in>;
    close $in or croak "$data_path: $!";
    shift @lines;
    return map { [ split /\t/msx, $_ ] } @lines;
}

my $curve = [ [ 0, 0 ], [ 2, 10 ], [ 3, 30 ], [ 6, 45 ] ];
my $pipe  = {
    start      => 1,
    end        => 0,
    length     => 400,
    diameter   => 0.3,
    roughness  => 120,
    minor_loss => 0,
    open       => 1
};

# One step: reservoir, pipe, junction, pipe, tank. Returns the new level.
sub one_step {
    my ( $name, $level, $dt, $table ) = @_;
    my $model = {
        junctions  => [ { elevation => 0, demand => 0 } ],
        reservoirs => [ { head      => 60 } ],
        tanks      => [
            {   elevation  => 40,
                init_level => $level,
                min_level  => 0,
                max_level  => 6,
                diameter   => 3
            }
        ],
        pipes          => [ $pipe, { %{$pipe}, start => 0, end => 2 } ],
        law            => { kind => 0, viscosity => 1e-6 },
        pattern        => [1],
        pattern_step   => $dt,
        hydraulic_step => $dt,
        steps          => 1,
    };
    my $results = { heads => [0], flows => [ 0, 0 ], levels => [ 0, 0 ] };
    fn($name)->(
        $model, [$table],
        { tolerance => 1e-12, max_iterations => 100 },
        { work => [ (0) x 32 ] }, $results
    );
    return $results->{levels}[1];
}

my @rows = rows();
is( scalar @rows, 4, 'four reference rows' );
for my $name (qw(eps_run_curve_euler eps_run_curve_trap)) {
    my $column = $name eq 'eps_run_curve_euler' ? 2 : 3;
    for my $row (@rows) {
        my $got  = one_step( $name, $row->[0], $row->[1], $curve );
        my $want = $row->[$column];
        ok( abs( $got - $want ) <= 1e-8 * abs($want), "$name level $row->[0], step $row->[1]" )
            || diag("$got vs $want");
    }

# Given a curve that misses the tank limits, when the run is called, then the usual exception comes.
    for my $bad ( [ [ 0, 0 ], [ 5, 9 ] ], [ [ 0, 9 ], [ 6, 1 ] ] ) {
        ok( dies { one_step( $name, 2, 10, $bad ) }, "$name refuses a bad curve" );
    }
}
done_testing;
1;
