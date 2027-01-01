package Math::RiceMath::FortranIo;

use strict;
use warnings;

use Exporter q{import};
use Scalar::Util qw(looks_like_number);
use File::Spec;
use FFI::CheckLib ();
use FFI::Platypus 2.00;
use FFI::Platypus::Buffer qw(scalar_to_buffer);
use Math::RiceMath::FortranIo::Error;

our $VERSION = 'v0.1.0';

our @EXPORT_OK = qw(
    parse_real_free parse_real_free_f32 parse_real_field parse_real_field_f32
    parse_int_field parse_radix_field parse_logical_field
    digits_fixed digits_exp expand_tabs trim
    list_read list_write
    compare_text compare_arrays compare_arrays_f32 replay_report
);
our %EXPORT_TAGS = ( all => \@EXPORT_OK );

my $ERR = 'Math::RiceMath::FortranIo::Error';

my %KIND_NAME = (
    1 => 'invalid-input',
    2 => 'length',
    3 => 'overflow',
    4 => 'null-pointer',
    5 => 'internal',
);
my $LENGTH = 2;

# Kind codes of the C header.
my %VALUE_KIND = ( i4 => 0, i8 => 1, r4 => 2, r8 => 3, c4 => 4, c8 => 5, l => 6, a => 7 );

my $ffi;
my %fn;

my $LIBRARY = 'ricemath_fortranio_capi';

# The file names of the C library, for Linux, macOS and Windows.
sub _library_names {
    return ( "lib$LIBRARY.so", "lib$LIBRARY.dylib", "$LIBRARY.dll" );
}

# The target folders of the repository (the module is in perl/lib/Math/RiceMath/).
sub _target_dirs {
    my $here = File::Spec->rel2abs( ( File::Spec->splitpath(__FILE__) )[1] );
    my $root = File::Spec->catdir( $here, ( File::Spec->updir ) x 4 );
    return map { File::Spec->catdir( $root, 'target', $_ ) } qw(release debug);
}

# The path of the C library, or undef. Order: the variable, Alien::RiceMath, the system folders, the target folder.
sub _find_library {
    my (%opt) = @_;
    my $env = $ENV{RICEMATH_FORTRANIO_LIB};
    return $env if defined $env && $env ne q{} && -f $env;
    my $alien = eval {
        require Alien::RiceMath;
        my ($lib) = Alien::RiceMath->dynamic_libs;
        $lib;
    };
    return $alien if $alien;
    my $system = FFI::CheckLib::find_lib( lib => $LIBRARY );
    return $system if $system;
    my @dirs = $opt{target_dirs} ? @{ $opt{target_dirs} } : _target_dirs();
    for my $dir (@dirs) {
        for my $name ( _library_names() ) {
            my $path = File::Spec->catfile( $dir, $name );
            return $path if -f $path;
        }
    }
    return;
}

sub _ffi {
    return $ffi if $ffi;
    my $path = _find_library();
    $ERR->throw(
        kind   => 'internal',
        name   => 'library',
        reason => "the C library $LIBRARY is not found; install the package Alien::RiceMath "
            . 'or the system package of the library, or set RICEMATH_FORTRANIO_LIB to its path',
    ) if !$path;
    $ffi = FFI::Platypus->new( api => 2 );
    $ffi->lib($path);
    return $ffi;
}

sub _call {
    my ( $name, $types, @args ) = @_;
    my $f = $fn{$name} ||= _ffi()->function( "rm_fortranio_$name" => $types => 'sint32' );
    return $f->call(@args);
}

sub _free_call {
    my ( $name, $handle ) = @_;
    my $f = $fn{"free_$name"} ||= _ffi()->function( "rm_fortranio_${name}_free" => ['opaque'] => 'void' );
    $f->call($handle);
    return;
}

# A zero filled buffer and the address of it.
sub _buf {
    my ($size) = @_;
    my $b = "\0" x $size;
    my ($p) = scalar_to_buffer($b);
    return ( \$b, $p );
}

# Input text as UTF-8 bytes: the buffer, its address and its length.
sub _text {
    my ( $text, $name ) = @_;
    $ERR->throw( kind => 'invalid-input', name => $name, reason => 'a value is required' ) if !defined $text;
    my $b = "$text";
    utf8::encode($b);
    my ( $p, $n ) = scalar_to_buffer($b);
    return ( \$b, $p, $n );
}

sub _bytes {
    my ( $data, $name ) = @_;
    $ERR->throw( kind => 'invalid-input', name => $name, reason => 'a value is required' ) if !defined $data;
    my $b = "$data";
    utf8::downgrade( $b, 1 )
        or $ERR->throw( kind => 'invalid-input', name => $name, reason => 'bytes are required, not wide characters' );
    my ( $p, $n ) = scalar_to_buffer($b);
    return ( \$b, $p, $n );
}

sub _uint {
    my ( $v, $name ) = @_;
    $ERR->throw( kind => 'invalid-input', name => $name, reason => 'a number is required' )
        if !defined $v || $v !~ /\A[0-9]+\z/;
    return $v + 0;
}

sub _int {
    my ( $v, $name ) = @_;
    $ERR->throw( kind => 'invalid-input', name => $name, reason => 'an integer is required' )
        if !defined $v || $v !~ /\A[-+]?[0-9]+\z/;
    return $v + 0;
}

sub _real {
    my ( $v, $name ) = @_;
    $ERR->throw( kind => q{invalid-input}, name => $name, reason => q{a number is required} )
        if !defined $v || ref $v || !looks_like_number($v);
    return $v;
}

sub _blanks {
    my ( $v, $name ) = @_;
    $v = 'null' if !defined $v;
    return 0 if $v eq 'null' || $v eq '0';
    return 1 if $v eq 'zero' || $v eq '1';
    $ERR->throw( kind => 'invalid-input', name => $name, reason => "use 'null' or 'zero'" );
    return;
}

sub _detail { return _buf(176) }

sub _check {
    my ( $status, $detail ) = @_;
    return if $status == 0;
    my ( $kind, $position, $name, $reason ) = unpack 'l x4 Q Z32 Z128', $detail;
    $ERR->throw(
        kind     => $KIND_NAME{$status} || 'internal',
        name     => $name,
        reason   => $reason,
        position => $position,
    );
    return;
}

# Runs $code->($out_address, $cap, $needed_address, $detail_address) with a buffer that grows once if needed.
sub _grow {
    my ( $code, $nul ) = @_;
    my $cap = 256;
    for my $try ( 1 .. 2 ) {
        my ( $out, $op ) = _buf($cap);
        my ( $need, $np ) = _buf(8);
        my ( $det, $dp ) = _detail();
        my $status = $code->( $op, $cap, $np, $dp );
        my $n = unpack 'Q', $$need;
        if ( $status == $LENGTH && $try == 1 && $n > $cap ) {
            $cap = $n;
            next;
        }
        _check( $status, $$det );
        return substr( $$out, 0, $nul ? $n - 1 : $n );
    }
    return;
}

sub _decode {
    my ($bytes) = @_;
    utf8::decode($bytes);
    return $bytes;
}

# ---- numbers ----

sub _free {
    my ( $name, $text, $pack ) = @_;
    my ( $tb, $tp, $tn ) = _text( $text, 'text' );
    my ( $out, $op ) = _buf(8);
    my ( $det, $dp ) = _detail();
    _check( _call( $name, [ 'opaque', 'size_t', 'opaque', 'opaque' ], $tp, $tn, $op, $dp ), $$det );
    return unpack $pack, $$out;
}

sub parse_real_free     { return _free( 'parse_real_free',     $_[0], 'd' ) }
sub parse_real_free_f32 { return _free( 'parse_real_free_f32', $_[0], 'f' ) }

sub _field {
    my ( $name, $pack, $text, $w, $d, $scale, $blanks ) = @_;
    my ( $tb, $tp, $tn ) = _text( $text, 'text' );
    $w = _uint( $w, 'w' );
    $d = _uint( $d, 'd' );
    $scale = _int( defined $scale ? $scale : 0, 'scale' );
    my $bz = _blanks( $blanks, 'blanks' );
    my ( $out, $op ) = _buf(8);
    my ( $det, $dp ) = _detail();
    my $t = [ 'opaque', 'size_t', 'size_t', 'size_t', 'sint32', 'sint32', 'opaque', 'opaque' ];
    _check( _call( $name, $t, $tp, $tn, $w, $d, $scale, $bz, $op, $dp ), $$det );
    return unpack $pack, $$out;
}

sub parse_real_field     { return _field( 'parse_real_field',     'd', @_ ) }
sub parse_real_field_f32 { return _field( 'parse_real_field_f32', 'f', @_ ) }

sub parse_int_field {
    my ( $text, $w, $blanks ) = @_;
    my ( $tb, $tp, $tn ) = _text( $text, 'text' );
    $w = _uint( $w, 'w' );
    my $bz = _blanks( $blanks, 'blanks' );
    my ( $out, $op ) = _buf(8);
    my ( $det, $dp ) = _detail();
    my $t = [ 'opaque', 'size_t', 'size_t', 'sint32', 'opaque', 'opaque' ];
    _check( _call( 'parse_int_field', $t, $tp, $tn, $w, $bz, $op, $dp ), $$det );
    return unpack 'q', $$out;
}

sub parse_radix_field {
    my ( $text, $w, $radix, $blanks ) = @_;
    my ( $tb, $tp, $tn ) = _text( $text, 'text' );
    $w = _uint( $w, 'w' );
    $radix = _uint( $radix, 'radix' );
    my $bz = _blanks( $blanks, 'blanks' );
    my ( $out, $op ) = _buf(8);
    my ( $det, $dp ) = _detail();
    my $t = [ 'opaque', 'size_t', 'size_t', 'uint32', 'sint32', 'opaque', 'opaque' ];
    _check( _call( 'parse_radix_field', $t, $tp, $tn, $w, $radix, $bz, $op, $dp ), $$det );
    return unpack 'Q', $$out;
}

sub parse_logical_field {
    my ( $text, $w ) = @_;
    my ( $tb, $tp, $tn ) = _text( $text, 'text' );
    $w = _uint( $w, 'w' );
    my ( $out, $op ) = _buf(4);
    my ( $det, $dp ) = _detail();
    my $t = [ 'opaque', 'size_t', 'size_t', 'opaque', 'opaque' ];
    _check( _call( 'parse_logical_field', $t, $tp, $tn, $w, $op, $dp ), $$det );
    return unpack( 'l', $$out ) ? 1 : 0;
}

sub digits_fixed {
    my ( $x, $d ) = @_;
    $x = _real( $x, 'x' );
    $d = _uint( $d, 'd' );
    my $t = [ 'double', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque' ];
    return _decode( _grow( sub { _call( 'digits_fixed', $t, $x, $d, @_ ) }, 1 ) );
}

sub digits_exp {
    my ( $x, $n ) = @_;
    $x = _real( $x, 'x' );
    $n = _uint( $n, 'n' );
    my ( $ex, $ep ) = _buf(4);
    my $t = [ 'double', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque', 'opaque' ];
    my $digits = _grow(
        sub {
            my ( $op, $cap, $np, $dp ) = @_;
            return _call( 'digits_exp', $t, $x, $n, $op, $cap, $np, $ep, $dp );
        },
        1
    );
    return ( $digits, unpack( 'l', $$ex ) );
}

sub _text_filter {
    my ( $name, $text ) = @_;
    my ( $tb, $tp, $tn ) = _text( $text, 'text' );
    my $t = [ 'opaque', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque' ];
    return _decode( _grow( sub { _call( $name, $t, $tp, $tn, @_ ) }, 1 ) );
}

sub expand_tabs { return _text_filter( 'expand_tabs', $_[0] ) }
sub trim        { return _text_filter( 'trim',        $_[0] ) }

# ---- tagged values ----

# A value is [ type, value ] with the type i4, i8, r4, r8, c4, c8, l or a. A complex value is [ re, im ].
sub _pack_values {
    my ($values) = @_;
    $ERR->throw( kind => 'invalid-input', name => 'values', reason => 'an array reference is required' )
        if ref $values ne 'ARRAY';
    my ( $all, @keep ) = ('');
    for my $v (@$values) {
        $ERR->throw( kind => 'invalid-input', name => 'values', reason => 'each value is [type, value]' )
            if ref $v ne 'ARRAY' || @$v != 2;
        my ( $type, $x ) = @$v;
        my $code = $VALUE_KIND{ $type // q{} };
        $ERR->throw( kind => 'invalid-input', name => 'values', reason => 'unknown type' ) if !defined $code;
        my ( $i, $re, $im, $p, $n ) = ( 0, 0, 0, 0, 0 );
        if ( $type eq 'i4' || $type eq 'i8' ) {
            $i = _int( $x, 'values' );
        }
        elsif ( $type eq 'r4' || $type eq 'r8' ) {
            $re = _real( $x, 'values' );
        }
        elsif ( $type eq 'c4' || $type eq 'c8' ) {
            $ERR->throw( kind => 'invalid-input', name => 'values', reason => 'a complex value is [re, im]' )
                if ref $x ne 'ARRAY' || @$x != 2;
            ( $re, $im ) = ( _real( $x->[0], 'values' ), _real( $x->[1], 'values' ) );
        }
        elsif ( $type eq 'l' ) {
            $i = $x ? 1 : 0;
        }
        else {
            my ( $b, $bp, $bn ) = _text( $x, 'values' );
            push @keep, $b;
            ( $p, $n ) = ( $bp, $bn );
        }
        $all .= pack 'l x4 q d d Q Q', $code, $i, $re, $im, $p, $n;
    }
    push @keep, \$all;
    my ( $ap, $an ) = scalar_to_buffer($all);
    return ( \@keep, $ap, scalar @$values );
}

# A type is i4, i8, r4, r8, c4, c8, l, or a followed by the width (a10).
sub _read_slots {
    my ($types) = @_;
    $ERR->throw( kind => 'invalid-input', name => 'types', reason => 'an array reference is required' )
        if ref $types ne 'ARRAY';
    my ( $all, @texts, @list ) = ('');
    for my $type (@$types) {
        $ERR->throw( kind => 'invalid-input', name => 'types', reason => 'a type is required' ) if !defined $type;
        my ( $base, $width ) = $type =~ /\A(a)([0-9]+)\z/ ? ( 'a', $1 eq 'a' ? $2 : 0 ) : ( $type, 0 );
        my $code = $VALUE_KIND{$base};
        $ERR->throw( kind => 'invalid-input', name => 'types', reason => "unknown type '$type'" ) if !defined $code;
        my ( $tb, $tp ) = ( undef, 0 );
        ( $tb, $tp ) = _buf( $width + 1 ) if $width > 0;
        push @texts, $tb;
        push @list, [ $base, $width ];
        $all .= pack 'l x4 q d d Q Q', $code, 0, 0, 0, $tp, $width;
    }
    my ( $ap, $an ) = scalar_to_buffer($all);
    return ( \$all, $ap, \@texts, \@list );
}

sub _unpack_slots {
    my ( $all, $texts, $list ) = @_;
    my @out;
    for my $k ( 0 .. $#$list ) {
        my ( $code, $i, $re, $im, $p, $n ) = unpack 'l x4 q d d Q Q', substr( $$all, $k * 48, 48 );
        my $base = $list->[$k][0];
        if    ( $base eq 'i4' || $base eq 'i8' ) { push @out, $i }
        elsif ( $base eq 'l' )                   { push @out, $i ? 1 : 0 }
        elsif ( $base eq 'c4' || $base eq 'c8' ) { push @out, [ $re, $im ] }
        elsif ( $base eq 'a' ) { push @out, $n > 0 ? _decode( substr( ${ $texts->[$k] }, 0, $n ) ) : q{} }
        else                   { push @out, $re }
    }
    return @out;
}

# ---- FORMAT ----

package Math::RiceMath::FortranIo::Format;

use strict;
use warnings;

sub parse {
    my ( $class, $text ) = @_;
    my ( $tb, $tp, $tn ) = Math::RiceMath::FortranIo::_text( $text, 'text' );
    my ( $out, $op ) = Math::RiceMath::FortranIo::_buf(8);
    my ( $det, $dp ) = Math::RiceMath::FortranIo::_detail();
    my $t = [ 'opaque', 'size_t', 'opaque', 'opaque' ];
    Math::RiceMath::FortranIo::_check( Math::RiceMath::FortranIo::_call( 'format_parse', $t, $tp, $tn, $op, $dp ),
        $$det );
    return bless { handle => unpack( 'Q', $$out ) }, $class;
}

sub read {
    my ( $self, $records, $types ) = @_;
    my ( $rb, $rp, $rn ) = Math::RiceMath::FortranIo::_text( $records, 'records' );
    my ( $all, $ap, $texts, $list ) = Math::RiceMath::FortranIo::_read_slots($types);
    my ( $det, $dp ) = Math::RiceMath::FortranIo::_detail();
    my $t = [ 'opaque', 'opaque', 'size_t', 'opaque', 'size_t', 'opaque' ];
    Math::RiceMath::FortranIo::_check(
        Math::RiceMath::FortranIo::_call( 'format_read', $t, $self->{handle}, $rp, $rn, $ap, scalar @$list, $dp ),
        $$det );
    return Math::RiceMath::FortranIo::_unpack_slots( $all, $texts, $list );
}

sub write {
    my ( $self, $values ) = @_;
    my ( $keep, $ap, $n ) = Math::RiceMath::FortranIo::_pack_values($values);
    my $t = [ 'opaque', 'opaque', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque' ];
    my $text = Math::RiceMath::FortranIo::_decode(
        Math::RiceMath::FortranIo::_grow(
            sub {
                my ( $op, $cap, $np, $dp ) = @_;
                return Math::RiceMath::FortranIo::_call( 'format_write', $t, $self->{handle}, $ap, $n, $op, $cap, $np,
                    $dp );
            },
            1
        )
    );
    my @records = split /\n/, $text, -1;
    pop @records if @records && $records[-1] eq q{};
    return @records;
}

sub DESTROY {
    my ($self) = @_;
    Math::RiceMath::FortranIo::_free_call( 'format', delete $self->{handle} ) if $self->{handle};
    return;
}

# ---- unformatted records ----

package Math::RiceMath::FortranIo::Records;

use strict;
use warnings;

sub new {
    my ( $class, $data, %opt ) = @_;
    my ( $db, $dp, $dn ) = Math::RiceMath::FortranIo::_bytes( $data, 'data' );
    my ( $marker, $endian ) = Math::RiceMath::FortranIo::_layout(%opt);
    my ( $out, $op ) = Math::RiceMath::FortranIo::_buf(8);
    my ( $det, $dp2 ) = Math::RiceMath::FortranIo::_detail();
    my $t = [ 'opaque', 'size_t', 'sint32', 'sint32', 'opaque', 'opaque' ];
    Math::RiceMath::FortranIo::_check(
        Math::RiceMath::FortranIo::_call( 'records_new', $t, $dp, $dn, $marker, $endian, $op, $dp2 ), $$det );
    return bless { handle => unpack( 'Q', $$out ) }, $class;
}

sub next {
    my ($self) = @_;
    my ( $has, $hp ) = Math::RiceMath::FortranIo::_buf(4);
    my $t = [ 'opaque', 'opaque', 'size_t', 'opaque', 'opaque', 'opaque' ];
    my $record = Math::RiceMath::FortranIo::_grow(
        sub {
            my ( $op, $cap, $np, $dp ) = @_;
            return Math::RiceMath::FortranIo::_call( 'records_next', $t, $self->{handle}, $op, $cap, $np, $hp, $dp );
        },
        0
    );
    return unpack( 'l', $$has ) ? $record : undef;
}

sub DESTROY {
    my ($self) = @_;
    Math::RiceMath::FortranIo::_free_call( 'records', delete $self->{handle} ) if $self->{handle};
    return;
}

package Math::RiceMath::FortranIo::Writer;

use strict;
use warnings;

sub new {
    my ( $class, %opt ) = @_;
    my ( $marker, $endian ) = Math::RiceMath::FortranIo::_layout(%opt);
    my ( $out, $op ) = Math::RiceMath::FortranIo::_buf(8);
    my ( $det, $dp ) = Math::RiceMath::FortranIo::_detail();
    my $t = [ 'sint32', 'sint32', 'opaque', 'opaque' ];
    Math::RiceMath::FortranIo::_check( Math::RiceMath::FortranIo::_call( 'writer_new', $t, $marker, $endian, $op, $dp ),
        $$det );
    return bless { handle => unpack( 'Q', $$out ) }, $class;
}

sub write {
    my ( $self, $data ) = @_;
    my ( $db, $dp, $dn ) = Math::RiceMath::FortranIo::_bytes( $data, 'data' );
    my ( $det, $ep ) = Math::RiceMath::FortranIo::_detail();
    my $t = [ 'opaque', 'opaque', 'size_t', 'opaque' ];
    Math::RiceMath::FortranIo::_check(
        Math::RiceMath::FortranIo::_call( 'writer_write', $t, $self->{handle}, $dp, $dn, $ep ), $$det );
    return $self;
}

sub bytes {
    my ($self) = @_;
    my $t = [ 'opaque', 'opaque', 'size_t', 'opaque', 'opaque' ];
    return Math::RiceMath::FortranIo::_grow(
        sub {
            my ( $op, $cap, $np, $dp ) = @_;
            return Math::RiceMath::FortranIo::_call( 'writer_bytes', $t, $self->{handle}, $op, $cap, $np, $dp );
        },
        0
    );
}

sub DESTROY {
    my ($self) = @_;
    Math::RiceMath::FortranIo::_free_call( 'writer', delete $self->{handle} ) if $self->{handle};
    return;
}

package Math::RiceMath::FortranIo;

sub _layout {
    my (%opt) = @_;
    my $marker = defined $opt{marker} ? $opt{marker} : 4;
    my $endian = defined $opt{endian} ? $opt{endian} : 'little';
    $ERR->throw( kind => 'invalid-input', name => 'marker', reason => 'use 4 or 8' )
        if $marker !~ /\A[48]\z/;
    $ERR->throw( kind => 'invalid-input', name => 'endian', reason => "use 'little' or 'big'" )
        if $endian ne 'little' && $endian ne 'big';
    return ( $marker + 0, $endian eq 'big' ? 1 : 0 );
}

# ---- list-directed ----

sub list_read {
    my ( $text, $types, %opt ) = @_;
    my ( $tb, $tp, $tn ) = _text( $text, 'text' );
    my ( $all, $ap, $texts, $list ) = _read_slots($types);
    my ( $def, $fp ) = _buf( @$list ? scalar @$list : 1 );
    my ( $det, $dp ) = _detail();
    my $t = [ 'opaque', 'size_t', 'sint32', 'opaque', 'size_t', 'opaque', 'opaque' ];
    _check( _call( 'list_read', $t, $tp, $tn, $opt{decimal_comma} ? 1 : 0, $ap, scalar @$list, $fp, $dp ), $$det );
    my @values    = _unpack_slots( $all, $texts, $list );
    my @defaulted = map { ord( substr( $$def, $_, 1 ) ) ? 1 : 0 } 0 .. $#$list;
    return ( \@values, \@defaulted );
}

sub list_write {
    my ( $values, $line_length ) = @_;
    my ( $keep, $ap, $n ) = _pack_values($values);
    $line_length = _uint( defined $line_length ? $line_length : 80, 'line_length' );
    my $t = [ 'opaque', 'size_t', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque' ];
    return _decode( _grow( sub { _call( 'list_write', $t, $ap, $n, $line_length, @_ ) }, 1 ) );
}

# ---- compare and replay ----

sub _options {
    my ($o) = @_;
    return ( undef, 0 ) if !defined $o;
    $ERR->throw( kind => 'invalid-input', name => 'options', reason => 'a hash reference is required' )
        if ref $o ne 'HASH';
    my $packed = pack 'd d l l l x4', _real( $o->{abs_tol} // 0, 'options' ), _real( $o->{rel_tol} // 0, 'options' ),
        _int( $o->{printed_digits} // 0, 'options' ), $o->{nan_equal} ? 1 : 0, $o->{exact_blanks} ? 1 : 0;
    my ($p) = scalar_to_buffer($packed);
    return ( \$packed, $p );
}

sub compare_text {
    my ( $a, $b, $options ) = @_;
    my ( $ab, $ap, $an ) = _text( $a, 'a' );
    my ( $bb, $bp, $bn ) = _text( $b, 'b' );
    my ( $ob, $op ) = _options($options);
    my ( $eq, $eqp ) = _buf(4);
    my $t = [ 'opaque', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque', 'size_t', 'opaque', 'opaque', 'opaque' ];
    my $report = _decode(
        _grow(
            sub {
                my ( $out, $cap, $np, $dp ) = @_;
                return _call( 'compare_text', $t, $ap, $an, $bp, $bn, $op, $out, $cap, $np, $eqp, $dp );
            },
            1
        )
    );
    return ( unpack( 'l', $$eq ) ? 1 : 0, $report );
}

sub _compare_arrays {
    my ( $name, $pack, $a, $b, $shape, $options ) = @_;
    for my $pair ( [ a => $a ], [ b => $b ] ) {
        $ERR->throw( kind => 'invalid-input', name => $pair->[0], reason => 'an array reference is required' )
            if ref $pair->[1] ne 'ARRAY';
    }
    $ERR->throw( kind => 'invalid-input', name => 'shape', reason => 'an array reference is required' )
        if ref $shape ne 'ARRAY';
    my @dims = map { _uint( $_, 'shape' ) } @$shape;
    my $abuf = pack "$pack*", map { _real( $_, 'a' ) } @$a;
    my $bbuf = pack "$pack*", map { _real( $_, 'b' ) } @$b;
    my $sbuf = pack 'Q*', @dims;
    my ($ap) = scalar_to_buffer($abuf);
    my ($bp) = scalar_to_buffer($bbuf);
    my ($sp) = scalar_to_buffer($sbuf);
    my ( $ob, $op ) = _options($options);
    my ( $eq, $eqp ) = _buf(4);
    my $t = [ 'opaque', 'opaque', 'size_t', 'opaque', 'size_t', 'opaque', 'opaque', 'size_t', 'opaque', 'opaque',
        'opaque' ];
    my $report = _decode(
        _grow(
            sub {
                my ( $out, $cap, $np, $dp ) = @_;
                return _call( $name, $t, $ap, $bp, scalar(@$a), $sp, scalar(@dims), $op, $out, $cap, $np, $eqp, $dp );
            },
            1
        )
    );
    return ( unpack( 'l', $$eq ) ? 1 : 0, $report );
}

sub compare_arrays     { return _compare_arrays( 'compare_arrays',     'd', @_ ) }
sub compare_arrays_f32 { return _compare_arrays( 'compare_arrays_f32', 'f', @_ ) }

sub replay_report {
    my ( $cases, $abs_tol, $rel_tol ) = @_;
    my ( $cb, $cp, $cn ) = _bytes( $cases, 'cases' );
    $abs_tol = _real( $abs_tol // 0, 'abs_tol' );
    $rel_tol = _real( $rel_tol // 0, 'rel_tol' );
    my ( $eq, $eqp ) = _buf(4);
    my $t = [ 'opaque', 'size_t', 'double', 'double', 'opaque', 'size_t', 'opaque', 'opaque', 'opaque' ];
    my $report = _decode(
        _grow(
            sub {
                my ( $out, $cap, $np, $dp ) = @_;
                return _call( 'replay_report', $t, $cp, $cn, $abs_tol, $rel_tol, $out, $cap, $np, $eqp, $dp );
            },
            1
        )
    );
    return ( unpack( 'l', $$eq ) ? 1 : 0, $report );
}

1;

__END__

=encoding utf8

=head1 NAME

Math::RiceMath::FortranIo - read and write numbers and records as a Fortran program does

=head1 SYNOPSIS

    use Math::RiceMath::FortranIo qw(parse_real_free digits_fixed);

    my $x = parse_real_free('1.5D3');    # 1500
    my $t = digits_fixed( 0.125, 2 );    # '0.12' (ties to even)

    my $format = Math::RiceMath::FortranIo::Format->parse('(I5,F8.3,A)');
    my ($record) = $format->write( [ [ i4 => 42 ], [ r8 => 3.14159 ], [ a => 'pi' ] ] );

=head1 DESCRIPTION

This module calls the C library C<ricemath_fortranio_capi> through L<FFI::Platypus>.
Each function of the C library has a Perl function.
The library is looked for in this order: the environment variable C<RICEMATH_FORTRANIO_LIB> (the path of the shared
library), the module C<Alien::RiceMath> when it is installed (it is never required), the library folders of the system
(through L<FFI::CheckLib>), and the C<target> folder of the repository. When nothing is found, the first call dies with
one error that says what to install and which variable to set.

A function that gets input that the library rejects dies with a
L<Math::RiceMath::FortranIo::Error> object. It has C<kind>, C<name> and C<reason>.

Text is Perl text; it goes to the library as UTF-8. Bytes (records of a file) are Perl byte strings.

A value for a FORMAT or a list is an array reference C<[ type, value ]>. The types are C<i4>, C<i8>, C<r4>, C<r8>,
C<c4>, C<c8> (a complex value is C<[ re, im ]>), C<l> (logical) and C<a> (text). To read, give a list of types; a text
type has its width, for example C<a10>.

=head1 FUNCTIONS

None is exported by default. C<:all> exports all of them.

=head2 parse_real_free

    my $x = parse_real_free($text);

Reads a real number in list-directed form: C<1.5>, C<.5>, C<1E3>, C<1D3>, C<1.5+3>, C<inf>, C<nan>.
Dies with kind C<invalid-input> and a position at the first bad byte.

=head2 parse_real_free_f32

Like C<parse_real_free>; the result is rounded once to a single real.

=head2 parse_real_field

    my $x = parse_real_field( $text, $w, $d, $scale, $blanks );

Reads an C<Fw.d> field of C<$w> characters. C<$scale> is the C<P> factor (0 by default).
C<$blanks> is C<'null'> (BN, the default) or C<'zero'> (BZ).

=head2 parse_real_field_f32

Like C<parse_real_field>; the result is rounded once to a single real.

=head2 parse_int_field

    my $i = parse_int_field( $text, $w, $blanks );

Reads an C<Iw> field. The result is a 64-bit integer. A larger number dies with kind C<overflow>.

=head2 parse_radix_field

    my $u = parse_radix_field( $text, $w, $radix, $blanks );

Reads a C<Bw>, C<Ow> or C<Zw> field. C<$radix> is 2, 8 or 16.

=head2 parse_logical_field

    my $l = parse_logical_field( $text, $w );

Reads an C<Lw> field. The result is 1 or 0.

=head2 digits_fixed

    my $digits = digits_fixed( $x, $d );

The exact digits of C<$x> with C<$d> places after the point.

=head2 digits_exp

    my ( $digits, $exponent ) = digits_exp( $x, $n );

C<$n> significant digits of C<$x> and the decimal exponent.

=head2 expand_tabs

Replaces tabs by blanks up to the next multiple of 8 columns.

=head2 trim

Removes the blanks at the end of a text, as Fortran C<TRIM> does.

=head2 list_read

    my ( $values, $defaulted ) = list_read( $text, \@types, decimal_comma => 0 );

Reads list-directed values. C<$defaulted> has 1 for each value that a null item left unset.

=head2 list_write

    my $text = list_write( \@values, $line_length );

Writes values in list-directed form. Each record ends with a newline. The line length is 80 by default.

=head2 compare_text

    my ( $equal, $report ) = compare_text( $a, $b, \%options );

Compares two texts by their numbers. The options are C<abs_tol>, C<rel_tol>, C<printed_digits>, C<nan_equal> and
C<exact_blanks>. Without options the numbers must be equal.

=head2 compare_arrays

    my ( $equal, $report ) = compare_arrays( \@a, \@b, \@shape, \%options );

Compares two arrays of doubles of the given shape (column-major).

=head2 compare_arrays_f32

Like C<compare_arrays>, with single reals.

=head2 replay_report

    my ( $equal, $report ) = replay_report( $cases, $abs_tol, $rel_tol );

Replays recorded calls (the bytes of an C<rmcase 1> file) against their own recorded outputs.

=head1 CLASSES

=head2 parse

    my $format = Math::RiceMath::FortranIo::Format->parse('(I5,F8.3)');

Parses a FORMAT text. The object frees its C handle when it goes away.

=head2 read

    my @values = $format->read( $records, \@types );

Reads values with the FORMAT. Records are separated by newlines.

=head2 write

    my @records = $format->write( \@values );

Writes values with the FORMAT. The result is the list of records.
A C<Math::RiceMath::FortranIo::Writer> has a C<write> method too: C<< $writer->write($bytes) >> appends one record.

=head2 new

    my $records = Math::RiceMath::FortranIo::Records->new( $bytes, marker => 4, endian => 'little' );
    my $writer  = Math::RiceMath::FortranIo::Writer->new( marker => 4, endian => 'little' );

Opens a reader on the bytes of an unformatted sequential file, or a writer. C<marker> is 4 or 8.
C<endian> is C<'little'> or C<'big'>.

=head2 next

    while ( defined( my $record = $records->next ) ) { ... }

Gives the next record as bytes, or C<undef> at the end of the data.

=head2 bytes

Gives the bytes that a writer holds.

=head2 DESTROY

Perl calls C<< Format->DESTROY >>, C<< Records->DESTROY >> or C<< Writer->DESTROY >>
when the corresponding object is destroyed. Each method releases its C handle.
Callers let Perl manage the lifetime of the object.

=head1 LICENCE

MIT or Apache-2.0.

=cut

