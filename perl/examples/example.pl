use strict;
use warnings;
use Math::RiceMath::FortranIo qw(parse_real_free digits_fixed compare_text);

print parse_real_free('1.5D3'), "\n";
print digits_fixed( 0.125, 2 ), "\n";

my $format = Math::RiceMath::FortranIo::Format->parse('(I5,F8.3,A)');
my ($record) = $format->write( [ [ i4 => 42 ], [ r8 => 3.14159 ], [ a => 'pi' ] ] );
print "$record\n";

my ( $equal, $report ) = compare_text( "1.0\n", "1.0000001\n", { rel_tol => 1e-3 } );
print $equal ? "equal\n" : "different\n";

eval { parse_real_free('abc') };
if ( ref $@ ) {
    print join( ' ', $@->kind, $@->name, $@->position ), "\n";
}
