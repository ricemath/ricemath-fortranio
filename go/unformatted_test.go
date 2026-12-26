package fortranio

import (
	"bytes"
	"encoding/hex"
	"errors"
	"reflect"
	"strings"
	"testing"
)

type unfVariant struct {
	name   string
	layout Layout
}

var unfVariants = []unfVariant{
	{"m4le", Layout{Marker4, Little}}, {"m8le", Layout{Marker8, Little}},
	{"m4be", Layout{Marker4, Big}}, {"m8be", Layout{Marker8, Big}},
}

// loadUnf reads tests/data/unfmt_<v>.out: lines of two keys and a hex text.
func loadUnf(t *testing.T, v string) map[string][]byte {
	t.Helper()
	m := map[string][]byte{}
	for _, line := range strings.Split(strings.TrimRight(readData(t, "unfmt_"+v+".out"), "\n"), "\n") {
		p := strings.Fields(line)
		key := p[0] + " " + p[1]
		b := m[key]
		if len(p) > 2 {
			x, err := hex.DecodeString(p[2])
			if err != nil {
				t.Fatal(err)
			}
			b = append(b, x...)
		}
		m[key] = append([]byte{}, b...)
	}
	return m
}

func allRecords(t *testing.T, data []byte, l Layout) [][]byte {
	t.Helper()
	r := NewRecords(data, l)
	var out [][]byte
	for {
		rec, ok, err := r.Next()
		if err != nil {
			t.Fatal(err)
		}
		if !ok {
			return out
		}
		out = append(out, rec)
	}
}

func firstUnfError(data []byte, l Layout) error {
	r := NewRecords(data, l)
	for {
		_, ok, err := r.Next()
		if err != nil || !ok {
			return err
		}
	}
}

func TestUnformattedSequentialMatchesGfortran(t *testing.T) {
	for _, v := range unfVariants {
		d := loadUnf(t, v.name)
		file := d["FILE SEQ"]
		recs := allRecords(t, file, v.layout)
		if len(recs) != 6 {
			t.Fatalf("%s: %d records", v.name, len(recs))
		}
		w := NewRecordWriter(v.layout)
		w.SetMaxSubrecord(16)
		for i, rec := range recs {
			if !bytes.Equal(rec, d["DATA S"+string(rune('1'+i))]) {
				t.Fatalf("%s record %d", v.name, i+1)
			}
			w.WriteRecord(rec)
		}
		if !bytes.Equal(w.Bytes(), file) {
			t.Fatalf("%s: the writer differs from gfortran", v.name)
		}
	}
}

func TestUnformattedDetectLayout(t *testing.T) {
	for _, v := range unfVariants {
		file := loadUnf(t, v.name)["FILE SEQ"]
		want := Detection{Kind: DetectOne, Layouts: []Layout{v.layout}}
		if got := DetectLayout(file, uint64(len(file))); !reflect.DeepEqual(got, want) {
			t.Errorf("%s: %+v", v.name, got)
		}
		if got := DetectLayout(file[:40], uint64(len(file))); !reflect.DeepEqual(got, want) {
			t.Errorf("%s prefix: %+v", v.name, got)
		}
	}
	if DetectLayout(nil, 0).Kind != DetectNoMatch {
		t.Error("empty input must not match")
	}
	if DetectLayout(make([]byte, 16), 16).Kind != DetectSeveral {
		t.Error("empty records fit several layouts")
	}
}

func TestUnformattedWrongMarkers(t *testing.T) {
	layout := Layout{Marker4, Little}
	file := loadUnf(t, "m4le")["FILE SEQ"]
	bad := append([]byte{}, file...)
	bad[4+16+4+4+4+4-4] ^= 1
	err := firstUnfError(bad, layout)
	var e *Error
	if !errors.As(err, &e) || e.Kind != Mismatch || !strings.Contains(e.Reason, "record 1:") || e.Position <= 0 {
		t.Fatalf("mismatch: %v", err)
	}
	big := append([]byte{}, file...)
	big[3] = 0x7F
	if err := firstUnfError(big, layout); KindOf(err) != Limit || !errors.As(err, &e) || e.Position != 0 {
		t.Fatalf("too large: %v", err)
	}
	if err := firstUnfError(file[:30], layout); KindOf(err) != EndOfInput {
		t.Fatalf("cut: %v", err)
	}
	w := NewRecordWriter(layout)
	w.WriteRecord([]byte{1, 2, 3})
	w.WriteRecord([]byte{4, 5})
	b := append([]byte{}, w.Bytes()...)
	b[len(b)-1] = 9
	err = firstUnfError(b, layout)
	if !errors.As(err, &e) || e.Kind != Mismatch || !strings.Contains(e.Reason, "record 2:") || e.Position != len(b)-4 {
		t.Fatalf("second record: %v", err)
	}
	if err := firstUnfError([]byte{1, 2}, layout); KindOf(err) != EndOfInput {
		t.Fatal("a cut marker must fail")
	}
}

func TestUnformattedEmptyRecordAndReader(t *testing.T) {
	layout := Layout{Marker4, Little}
	recs := allRecords(t, make([]byte, 8), layout)
	if len(recs) != 1 || len(recs[0]) != 0 {
		t.Fatal("an empty record is valid")
	}
	r := NewRecordReader(recs[0], Little, 1)
	if _, err := r.Int(4); KindOf(err) != EndOfInput {
		t.Fatal("reading past the end must fail")
	}
	if r.Finish() != nil {
		t.Fatal("nothing is left")
	}
	if _, err := NewRecordReader([]byte{1}, Little, 1).Int(3); KindOf(err) != BadArgument {
		t.Fatal("a bad size must fail")
	}
	if err := NewRecordReader([]byte{1}, Little, 1).Finish(); KindOf(err) != Mismatch {
		t.Fatal("bytes left must fail")
	}
}

func TestUnformattedStreamLayoutRoundTrip(t *testing.T) {
	for _, v := range unfVariants {
		s := loadUnf(t, v.name)["FILE STR"]
		specs, err := ParseLayout("i4, r8, a3")
		if err != nil {
			t.Fatal(err)
		}
		r := NewRecordReader(s, v.layout.Endian, 0)
		vals, err := r.ReadFields(specs, 10)
		if err != nil || r.Finish() != nil || len(vals) != 3 {
			t.Fatalf("%s: %v %v", v.name, err, vals)
		}
		e := NewRecordEncoder(v.layout.Endian)
		if e.PutInt(4, vals[0].Int) != nil || e.PutReal(8, vals[1].Real8) != nil {
			t.Fatal("encode")
		}
		e.PutText(vals[2].Text, 3)
		if !bytes.Equal(e.Bytes(), s) {
			t.Fatalf("%s: encoded bytes differ", v.name)
		}
	}
}

func TestParseLayout(t *testing.T) {
	got, err := ParseLayout("i4, 3*r8 ,a10,c4,L1")
	want := []FieldSpec{{1, FieldInt, 4}, {3, FieldReal, 8}, {1, FieldText, 10}, {1, FieldComplex, 4}, {1, FieldLogical, 1}}
	if err != nil || !reflect.DeepEqual(got, want) {
		t.Fatalf("%v %+v", err, got)
	}
	for _, bad := range []string{"", "x4", "i3", "r2", "i", "a0", "0*i4", "x*i4", "i4,,r8", "c1", "l3"} {
		if _, err := ParseLayout(bad); KindOf(err) != BadFormat {
			t.Errorf("%q: want BadFormat, got %v", bad, err)
		}
	}
	if _, err := ParseLayout("9999999*i4"); KindOf(err) != Limit {
		t.Error("a large repeat count must give Limit")
	}
	if _, err := ParseLayout(strings.Repeat("i4,", MaxLayoutItems) + "i4"); KindOf(err) != Limit {
		t.Error("too many items must give Limit")
	}
}
