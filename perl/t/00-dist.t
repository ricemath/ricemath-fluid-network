package main;
use strict;
use warnings;
use Carp qw(croak);

use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin    ();
use version    ();

my $perl_dir = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );
my $root_dir = File::Spec->catdir( $perl_dir,     File::Spec->updir );

# Every file of perl/ is in MANIFEST and every MANIFEST line exists.
my %listed;
open my $mh, '<', File::Spec->catfile( $perl_dir, 'MANIFEST' ) or croak "MANIFEST: $!";
while ( my $line = <$mh> ) {
    chomp $line;
    next if $line eq q{};
    $listed{$line} = 1;
}
close $mh or croak "MANIFEST: $!";

my %found;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if !-f $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $perl_dir );
            $rel =~ s{\\}{/}gmsx;
            return if $rel =~ m{\Ablib/auto/|\Ablib/\.|\Ablib/.*\.(?:o|so|bs)\z|\Ablib/\.}msx;
            return
                if $rel
                =~ m{\A(?:META\.(?:yml|json)|MYMETA\.[^/]+|Makefile(?:\.old)?|pm_to_blib)\z}msx;
            return if $rel =~ m{\Ablib/}msx;
            $found{$rel} = 1;
        },
    },
    $perl_dir
);

for my $file ( sort keys %found ) {
    ok( $listed{$file}, "perl/$file is in MANIFEST" );
}
for my $file ( sort keys %listed ) {
    ok( -e File::Spec->catfile( $perl_dir, $file ), "MANIFEST line $file exists" );
}

# $VERSION equals the version of Cargo.toml.
my $cargo = File::Spec->catfile( $root_dir, 'Cargo.toml' );
require Math::RiceMath::FluidNetwork;
ok( version::is_strict($Math::RiceMath::FluidNetwork::VERSION), 'strict CPAN version' );
if ( -f $cargo ) {
    open my $ch, '<', $cargo or croak "Cargo.toml: $!";
    my $cargo_version;
    while ( my $line = <$ch> ) {
        if ( $line =~ m{\Aversion\s*=\s*"([^"]+)"}msx ) {
            $cargo_version = $1;
            last;
        }
    }
    close $ch or croak "Cargo.toml: $!";
    ( my $perl_version = $Math::RiceMath::FluidNetwork::VERSION ) =~ s{\Av}{}msx;
    is( $perl_version, $cargo_version, 'VERSION equals Cargo.toml' );
}
done_testing;
1;
