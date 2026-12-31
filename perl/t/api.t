package main;

use strict;
use warnings;

use Test::More;

use Math::RiceMath::FortranIo qw(:all);

my $E = 'Math::RiceMath::FortranIo::Error';

# An input that the library rejects gives an error with kind, name and reason.
for my $case (
    [ 'bad number',     sub { parse_real_free('abc') },                      'invalid-input', 'text' ],
    [ 'overflow',       sub { parse_int_field( '99999999999999999999', 20 ) }, 'overflow',      'text' ],
    [ 'negative width', sub { parse_real_field( '1', -1, 0 ) },              'invalid-input', 'w' ],
    [ 'no text',        sub { parse_real_free(undef) },                      'invalid-input', 'text' ],
    [ 'bad blanks',     sub { parse_int_field( '1', 1, 'x' ) },              'invalid-input', 'blanks' ],
    [ 'bad format',     sub { Math::RiceMath::FortranIo::Format->parse('(I5') }, 'invalid-input', 'format' ],
    [ 'bad type',       sub { list_write( [ [ x9 => 1 ] ] ) },               'invalid-input', 'values' ],
    [ 'bad layout',     sub { Math::RiceMath::FortranIo::Writer->new( marker => 5 ) }, 'invalid-input', 'marker' ],
    [ 'bad shape',      sub { compare_arrays( [1], [1], 'x' ) },             'invalid-input', 'shape' ],
) {
    my ( $label, $code, $kind, $name ) = @$case;
    eval { $code->() };
    my $e = $@;
    isa_ok( $e, $E, $label );
    is( $e->kind, $kind, "$label: kind" );
    is( $e->name, $name, "$label: name" ) if $label ne 'bad format';
    ok( length $e->reason, "$label: reason" );
    like( "$e", qr/\A\Q$kind\E: argument '/, "$label: text of the error" );
}

# Position of the first bad byte.
eval { parse_real_free('1.5x') };
is( $@->position, 3, 'position of the bad byte' );

# Number readers.
is( parse_real_free('1.5D3'),                   1500,  'D exponent' );
is( parse_real_free('1.5+3'),                   1500,  'sign without letter' );
is( parse_real_field( '  1234', 6, 2 ),         12.34, 'no point: last digits are the fraction' );
is( parse_int_field( ' -12', 4 ),               -12,   'integer field' );
is( parse_int_field( '9223372036854775807', 19 ), '9223372036854775807', 'largest int64' );
is( parse_radix_field( 'ff', 2, 16 ),           255,   'hex field' );
is( parse_logical_field( '.false.', 7 ),        0,     'logical false' );
is( parse_logical_field( ' T', 2 ),             1,     'logical true' );
is( parse_real_free_f32('0.1'), unpack( 'f', pack 'f', 0.1 ), 'single real is rounded once' );
is( parse_real_field_f32( '  0.1', 5, 1 ), unpack( 'f', pack 'f', 0.1 ), 'single real field' );

# Digits and text.
is( digits_fixed( 0.125, 2 ), '0.12', 'ties to even' );
my ( $digits, $exp ) = digits_exp( 1234.5, 6 );
is_deeply( [ $digits, $exp ], [ '123450', 3 ], 'digits and exponent' );
is( length expand_tabs("\tx"), 9, 'tab goes to column 8' );
is( trim("ab   "), 'ab', 'trim' );
is( digits_fixed( 1e300, 0 ) =~ tr/0-9//, 301, 'a long result grows the buffer' );

# FORMAT.
my $f = Math::RiceMath::FortranIo::Format->parse('(I5,F8.3,A)');
is_deeply( [ $f->write( [ [ i4 => 42 ], [ r8 => 3.14159 ], [ a => 'pi' ] ] ) ], ['   42   3.142pi'], 'format write' );
is_deeply( [ $f->read( '   42   3.142pi', [ 'i4', 'r8', 'a2' ] ) ], [ 42, 3.142, 'pi' ], 'format read' );
my $two = Math::RiceMath::FortranIo::Format->parse('(F6.2/F5.0)');
is_deeply( [ $two->read( "  1234\n12+3\n", [ 'r8', 'r8' ] ) ], [ 12.34, 12000 ], 'two records' );
is_deeply( [ Math::RiceMath::FortranIo::Format->parse('(I3,L2)')->read( ' 12 T', [ 'i8', 'l' ] ) ], [ 12, 1 ], 'logical' );
is_deeply( [ Math::RiceMath::FortranIo::Format->parse('(2F5.1)')->read( '  1.5 -2.5', ['c8'] ) ], [ [ 1.5, -2.5 ] ], 'complex' );

# List-directed.
my ( $values, $defaulted ) = list_read( '1 ,, abc', [ 'i4', 'i4', 'a3' ] );
is_deeply( $values,    [ 1, 0, 'abc' ], 'list read' );
is_deeply( $defaulted, [ 0, 1, 0 ],     'a null item is reported as defaulted' );
my ($comma) = list_read( '1,5', ['r8'], decimal_comma => 1 );
is_deeply( $comma, [1.5], 'decimal comma' );
like( list_write( [ [ i4 => 3 ], [ r8 => 1.5 ], [ l => 1 ], [ a => 'x' ] ] ), qr/\A\s+3\s+1\.5\d*\s+T x\n\z/, 'list write' );

# Unformatted records, round trip with 8-byte markers, big endian.
for my $layout ( [ 4, 'little' ], [ 8, 'big' ], [ 4, 'big' ] ) {
    my ( $marker, $endian ) = @$layout;
    my $w = Math::RiceMath::FortranIo::Writer->new( marker => $marker, endian => $endian );
    $w->write("abc")->write( "x" x 1000 )->write(q{});
    my $r = Math::RiceMath::FortranIo::Records->new( $w->bytes, marker => $marker, endian => $endian );
    is_deeply( [ $r->next, $r->next, $r->next ], [ 'abc', 'x' x 1000, q{} ], "records round trip: $marker $endian" );
    ok( !defined $r->next, 'end of data' );
}
eval { Math::RiceMath::FortranIo::Records->new( "\x05\0\0\0abc", marker => 4 )->next };
isa_ok( $@, $E, 'a cut record' );

# Compare.
my ( $equal, $report ) = compare_text( "1.0\n", "1.0000001\n", { rel_tol => 1e-3 } );
is( $equal, 1, 'equal within the tolerance' );
like( $report, qr/EQUAL/, 'report' );
( $equal, $report ) = compare_text( "1.0\n", "2.0\n" );
is( $equal, 0, 'different without a tolerance' );
( $equal ) = compare_arrays( [ 1, 2, 3, 4 ], [ 1, 2, 3, 4.0001 ], [ 2, 2 ], { abs_tol => 1e-3 } );
is( $equal, 1, 'arrays within the tolerance' );
( $equal ) = compare_arrays( [ 1, 2, 3, 4 ], [ 1, 2, 3, 5 ], [ 2, 2 ] );
is( $equal, 0, 'arrays that differ' );
( $equal ) = compare_arrays_f32( [ 1, 2 ], [ 1, 2 ], [2] );
is( $equal, 1, 'single arrays' );
eval { compare_arrays( [ 1, 2, 3 ], [ 1, 2, 3 ], [ 2, 2 ] ) };
isa_ok( $@, $E, 'a shape that does not fit' );

# Replay of recorded calls: a text that is not a case file is an error with a name.
eval { replay_report( 'not a case file', 0, 0 ) };
isa_ok( $@, $E, 'replay of bad data' );
ok( length $@->name, 'replay: the error has a name' );

done_testing;

1;
