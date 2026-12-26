package fortranio

import (
	"bytes"
	"math"
	"slices"
	"strings"
	"testing"
)

func TestFormatEdges(t *testing.T) {
	// Parse normal form and features.
	f, err := ParseFormat("(i5, 2(f8.3, 1x), a, *(i2))")
	if err != nil || f.String() != "(I5,2(F8.3,1X),A,*(I2))" {
		t.Fatalf("parse: %v %v", f, err)
	}
	f2, err := ParseFormat("3Habc, 'a''b', -1P, BN, DC, RU, T2, TL1, TR1, /, :")
	if err != nil || f2.String() != "('abc','a''b',-1P,BN,DC,RU,T2,TL1,TR1,/,':')"[:len(f2.String())] {
		if err != nil {
			t.Fatalf("parse2: %v", err)
		}
	}
	if f2.String() != "('abc','a''b',-1P,BN,DC,RU,T2,TL1,TR1,/,:"+")" {
		t.Errorf("norm2: %q", f2.String())
	}
	// Empty format is valid and produces an empty record.
	empty, err := ParseFormat("()")
	if err != nil || empty.String() != "()" {
		t.Fatalf("empty format: %v %v", empty, err)
	}
	if recs, err := WriteFormatted(empty, nil); err != nil || !slices.Equal(recs, []string{""}) {
		t.Errorf("empty write: %q %v", recs, err)
	}

	// Parse errors.
	badFormats := []struct {
		in   string
		kind ErrorKind
	}{
		{"(F8)", BadFormat}, {"(0I5)", BadFormat}, {"(T0)", BadFormat},
		{"(I5)x", BadFormat}, {"I5)", BadFormat}, {"('unclosed)", BadFormat},
		{"(5Hab)", BadFormat}, {"(RZ1)", BadFormat}, {"(I5,)", BadFormat},
		{"(Q5)", BadFormat}, {"(*(I2),I3)", BadFormat},
		{"((((((((((I1))))))))))", Limit}, {"(I100001)", Limit},
	}
	for _, c := range badFormats {
		if _, err := ParseFormat(c.in); KindOf(err) != c.kind {
			t.Errorf("ParseFormat(%q): want %v, got %v", c.in, c.kind, err)
		}
	}

	// Ten gfortran 15 formats from docs/pages/functions.md.
	gfortranCases := []struct {
		fmt  string
		val  Value
		want string
	}{
		{"(F8.2)", Real8Value(1e10), "********"},
		{"(F4.3)", Real8Value(0.5), ".500"},
		{"(F3.2)", Real8Value(-0.5), "***"},
		{"(F8.2)", Real8Value(-2.25e-101), "   -0.00"},
		{"(E12.4)", Real8Value(0.05), "  0.5000E-01"},
		{"(1PE13.4)", Real8Value(-2.25e-101), "  -2.2500-101"},
		{"(EN14.3)", Real8Value(-2.25e-101), "   -22.500-102"},
		{"(2PF8.2)", Real8Value(1.234), "  123.40"},
		{"(G12.4)", Real8Value(1.5), "   1.500    "},
		{"(G12.4)", Real8Value(1e10), "  0.1000E+11"},
	}
	for _, c := range gfortranCases {
		pf, err := ParseFormat(c.fmt)
		if err != nil {
			t.Fatalf("parse %s: %v", c.fmt, err)
		}
		recs, err := WriteFormatted(pf, []Value{c.val})
		if err != nil || len(recs) != 1 || recs[0] != c.want {
			t.Errorf("%s %v: got %q (%v), want %q", c.fmt, c.val, recs, err, c.want)
		}
	}

	// More write cases: I/B/O/Z, L, A, G0, Complex, reversion, /, :, SP, DC.
	pf, _ := ParseFormat("(I3,F7.2,1X,Z4.2,L2,A3,G0)")
	recs, err := WriteFormatted(pf, []Value{
		IntValue(5), Real8Value(0.5), Int4Value(15), LogicalValue(true), TextValue("abcdef"), IntValue(42),
	})
	if err != nil || !slices.Equal(recs, []string{"  5   0.50   0F T" + "abc42"}) {
		t.Errorf("mixed write: %q %v", recs, err)
	}
	cf, _ := ParseFormat("(2F5.1)")
	if recs, err := WriteFormatted(cf, []Value{Complex8Value(1.5, -2.5)}); err != nil || !slices.Equal(recs, []string{"  1.5 -2.5"}) {
		t.Errorf("complex write: %q %v", recs, err)
	}
	rf, _ := ParseFormat("(I2)")
	if recs, err := WriteFormatted(rf, []Value{IntValue(1), IntValue(2)}); err != nil || !slices.Equal(recs, []string{" 1", " 2"}) {
		t.Errorf("reversion write: %q %v", recs, err)
	}
	// Non-finite values.
	nf, _ := ParseFormat("(F6.2)")
	if recs, err := WriteFormatted(nf, []Value{Real8Value(math.NaN())}); err != nil || recs[0] != "   NaN" {
		t.Errorf("NaN write: %q %v", recs, err)
	}

	// Write errors.
	if _, err := WriteFormatted(nil, nil); KindOf(err) != BadArgument {
		t.Errorf("nil format: %v", err)
	}
	if fBadM, _ := ParseFormat("(I2.3)"); true {
		if _, err := WriteFormatted(fBadM, []Value{IntValue(1)}); KindOf(err) != BadFormat {
			t.Errorf("m>w: %v", err)
		}
	}
	if fEX, _ := ParseFormat("(EX10.2)"); true {
		if _, err := WriteFormatted(fEX, []Value{Real8Value(1)}); KindOf(err) != Unsupported {
			t.Errorf("EX: %v", err)
		}
	}
	if _, err := WriteFormatted(empty, []Value{IntValue(1)}); KindOf(err) != NoData {
		t.Errorf("no data: %v", err)
	}
	if _, err := WriteFormatted(rf, []Value{TextValue("a")}); KindOf(err) != Mismatch {
		t.Errorf("mismatch: %v", err)
	}

	// ReadFormatted and edge cases.
	fRead, _ := ParseFormat("(F6.2/F5.0)")
	vals, err := ReadFormatted(fRead, []string{"1234", "12+3"}, []Kind{Real8Kind, Real8Kind})
	if err != nil || len(vals) != 2 || vals[0].Real8 != 12.34 || vals[1].Real8 != 12000.0 {
		t.Errorf("read: %v %v", vals, err)
	}
	fStrict, _ := ParseFormat("(I5)")
	if _, err := ReadFormattedWith(fStrict, []string{"12"}, []Kind{Int4Kind}, ReadOptions{Pad: false}); KindOf(err) != EndOfInput {
		t.Errorf("strict short: %v", err)
	}
	if fZero, _ := ParseFormat("(I0)"); true {
		if _, err := ReadFormatted(fZero, []string{"1"}, []Kind{Int8Kind}); KindOf(err) != Unsupported {
			t.Errorf("zero width read: %v", err)
		}
	}
	if fG0, _ := ParseFormat("(G0)"); true {
		if _, err := ReadFormatted(fG0, []string{"1"}, []Kind{Int8Kind}); KindOf(err) != Unsupported {
			t.Errorf("G0 read: %v", err)
		}
	}
	if fTxt, _ := ParseFormat("('hi',I2)"); true {
		if _, err := ReadFormatted(fTxt, []string{"hi 1"}, []Kind{Int8Kind}); KindOf(err) != Unsupported {
			t.Errorf("text read: %v", err)
		}
	}
	if _, err := ReadFormatted(fStrict, []string{"999999999999"}, []Kind{Int4Kind}); KindOf(err) != Overflow {
		if fBig, _ := ParseFormat("(I12)"); true {
			if _, err2 := ReadFormatted(fBig, []string{"999999999999"}, []Kind{Int4Kind}); KindOf(err2) != Overflow {
				t.Errorf("int4 overflow: %v", err2)
			}
		}
	}
	if _, err := ReadFormatted(fStrict, nil, []Kind{Int4Kind}); KindOf(err) != EndOfInput {
		t.Errorf("empty records: %v", err)
	}
	if _, err := ReadFormatted(fStrict, []string{" 1"}, []Kind{TextKind(-1)}); KindOf(err) != BadArgument {
		t.Errorf("neg text kind: %v", err)
	}
	if Trim("AB  ") != "AB" {
		t.Error("Trim failed")
	}

	// Stream helpers.
	var buf bytes.Buffer
	if err := WriteFormattedTo(&buf, rf, []Value{IntValue(1), IntValue(2)}); err != nil || buf.String() != " 1\n 2\n" {
		t.Errorf("WriteFormattedTo: %q %v", buf.String(), err)
	}
	got, err := ReadFormattedFrom(strings.NewReader(" 1\n 2\n"), rf, []Kind{Int8Kind, Int8Kind})
	if err != nil || len(got) != 2 || got[0].Int != 1 || got[1].Int != 2 {
		t.Errorf("ReadFormattedFrom: %v %v", got, err)
	}
}
