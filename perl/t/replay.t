package main;

use strict;
use warnings;

use FindBin qw($Bin);
use File::Spec;
use Test::More;
no warnings q{portable};    ## no critic (TestingAndDebugging::ProhibitNoWarnings) # fixtures hold 64-bit hex literals

use Math::RiceMath::FortranIo qw(:all);

# Replays the gfortran fixtures of tests/data and compares the bits of each result.
plan skip_all => 'the fixtures of tests/data are not in this archive'
    if !-d File::Spec->catdir( $Bin, File::Spec->updir, File::Spec->updir, 'tests', 'data' );

sub data {
    my ($name) = @_;
    my $path = File::Spec->catfile( $Bin, File::Spec->updir, File::Spec->updir, 'tests', 'data', $name );
    open my $in, '<', $path or die "cannot open $path: $!";
    my @lines = grep { length } map { chomp; $_ } <$in>;
    close $in;
    return @lines;
}

sub bits64 { return uc unpack 'H*', pack 'd>', $_[0] }
sub bits32 { return uc unpack 'H*', pack 'f>', $_[0] }
sub from64 { return unpack 'd>', pack 'H*', $_[0] }
sub from32 { return unpack 'f>', pack 'H*', $_[0] }

my %blanks = ( Z => 'zero', B => 'null' );
my ( $bad, $count ) = ( 0, 0 );

# Checks one line: a last field ERR needs an error object with a kind, a name and a reason.
sub check {
    my ( $line, $last, $call, $want ) = @_;
    $count++;
    my @got = eval { $call->() };
    my $error = $@;
    if ( $last eq 'ERR' ) {
        my $ok = ref $error
            && $error->isa('Math::RiceMath::FortranIo::Error')
            && length $error->kind
            && length $error->name
            && length $error->reason;
        $bad++ if !$ok;
        diag("no error object: $line") if !$ok;
        return;
    }
    if ($error) {
        $bad++;
        diag("error '$error': $line");
        return;
    }
    my $ok = $want->(@got);
    if ( !$ok ) {
        $bad++;
        diag("different result: $line");
    }
    return;
}

for my $line ( data('numread.out') ) {
    my @p    = split /\|/, $line, -1;
    my $last = $p[-1];
    if ( $p[0] eq 'FREE' || $p[0] eq 'FREE4' ) {
        my $big = $p[0] eq 'FREE';
        check(
            $line, $last,
            sub { $big ? parse_real_free( $p[1] ) : parse_real_free_f32( $p[1] ) },
            sub { $last eq 'NAN' ? $_[0] != $_[0] : ( $big ? bits64( $_[0] ) : bits32( $_[0] ) ) eq $last }
        );
    }
    elsif ( $p[0] eq 'FIELD' ) {
        check(
            $line, $last,
            sub { parse_real_field( $p[5], $p[3], $p[4], $p[2], $blanks{ $p[1] } ) },
            sub { $last eq 'NAN' ? $_[0] != $_[0] : bits64( $_[0] ) eq $last }
        );
    }
    elsif ( $p[0] eq 'INT' ) {
        check( $line, $last, sub { parse_int_field( $p[3], $p[2], $blanks{ $p[1] } ) }, sub { $_[0] == $last } );
    }
    elsif ( $p[0] eq 'RADIX' ) {
        check( $line, $last, sub { parse_radix_field( $p[3], $p[2], $p[1], 'null' ) },
            sub { $_[0] == hex $last } );
    }
    elsif ( $p[0] eq 'LOGICAL' ) {
        check( $line, $last, sub { parse_logical_field( $p[2], $p[1] ) }, sub { $_[0] == ( $last eq 'T' ? 1 : 0 ) } );
    }
    elsif ( $p[0] eq 'FIXED' ) {
        ( my $want = $p[3] ) =~ s/\.\z//;
        check( $line, 'OK', sub { digits_fixed( from64( $p[1] ), $p[2] ) }, sub { $_[0] eq $want } );
    }
    elsif ( $p[0] eq 'EXP' ) {
        my ( $mant, $exp ) = split /E/, $p[3];
        $mant =~ s/\.//;
        check( $line, 'OK', sub { digits_exp( from64( $p[1] ), $p[2] ) }, sub { $_[0] eq $mant && $_[1] == $exp } );
    }
    else {
        $bad++;
        diag("unknown line: $line");
    }
}
cmp_ok( $count, '>', 1000, 'more than 1000 number lines replayed' );
is( $bad, 0, 'each number line agrees with the gfortran result bit for bit' );

# Writing with FORMAT: the same cases as tests/format_write_oracle.rs.
my @cases;
for my $line ( data('fmtwrite.out') ) {
    my @p    = split /\|/, $line, -1;
    my $text = join '|', @p[ 3 .. $#p ];
    if    ( $p[2] eq 'ERR' ) { push @cases, [ $p[0], $p[1], undef ] }
    elsif ( $p[2] eq '1' )   { push @cases, [ $p[0], $p[1], [$text] ] }
    else                     { push @{ $cases[-1][2] }, $text }
}
my ( $written, $different ) = ( 0, 0 );
for my $case (@cases) {
    my ( $fmt, $spec, $want ) = @$case;
    my @values;
    if ( $spec ne 'NONE' ) {
        for my $item ( split /;/, $spec ) {
            my ( $k, $x ) = split /:/, $item, 2;
            push @values, {
                I4 => sub { [ i4 => $x + 0 ] },
                I8 => sub { [ i8 => $x ] },
                R4 => sub { [ r4 => from32($x) ] },
                R8 => sub { [ r8 => from64($x) ] },
                L  => sub { [ l  => $x eq 'T' ] },
                A  => sub { [ a  => $x ] },
            }->{$k}->();
        }
    }
    my @got = eval { Math::RiceMath::FortranIo::Format->parse("($fmt)")->write( \@values ) };
    my $failed = $@;
    my $same = defined $want
        ? ( !$failed && join( "\n", @got ) eq join( "\n", @$want ) )
        : ( ref $failed && $failed->kind );
    $different++ if !$same;
    diag("different: $fmt | $spec") if !$same;
    $written++;
}
cmp_ok( $written, '>', 1000, 'more than 1000 FORMAT write cases replayed' );
is( $different, 0, 'each FORMAT write case agrees with gfortran' );

done_testing;

1;
