package fortranio

import (
	"bytes"
	"encoding/hex"
	"fmt"
	"os"
	"reflect"
	"strings"
	"testing"
)

// oracleFile returns the bytes of one file in tests/data/capture.out.
func oracleFile(t *testing.T, label string) []byte {
	t.Helper()
	lines := strings.Split(readData(t, "capture.out"), "\n")
	for i, l := range lines {
		var lab string
		var size int
		if n, _ := fmt.Sscanf(l, "FILE %s %d", &lab, &size); n == 2 && lab == label {
			var out []byte
			for j := i + 1; len(out) < size && j < len(lines); j++ {
				b, err := hex.DecodeString(strings.TrimSpace(lines[j]))
				if err != nil {
					t.Fatal(err)
				}
				out = append(out, b...)
			}
			return out
		}
	}
	t.Fatalf("no file %s", label)
	return nil
}

func TestCaptureGfortranFileReadsAllKinds(t *testing.T) {
	r, err := NewCaseReader(bytes.NewReader(oracleFile(t, "A")))
	if err != nil {
		t.Fatal(err)
	}
	c, err := r.NextCall()
	if err != nil || c == nil || c.Name != "ALLKINDS" || c.Number != 1 || len(c.Args) != 11 {
		t.Fatalf("%v %+v", err, c)
	}
	by := func(n string) *CaptureArg {
		for i := range c.Args {
			if c.Args[i].Name == n {
				return &c.Args[i]
			}
		}
		t.Fatalf("no argument %s", n)
		return nil
	}
	b, _ := by("I8").BeforeData()
	if !reflect.DeepEqual(b.Ints, []int64{10, -20}) || !reflect.DeepEqual(by("I8").Lower, []int32{0}) {
		t.Fatalf("I8 %+v", b)
	}
	if d, _ := by("R4").BeforeData(); d.Kind != DataReal || d.Reals[0] != 1.5 {
		t.Fatal("R4")
	}
	r8 := by("R8")
	before, _ := r8.BeforeData()
	after, _ := r8.AfterData()
	if r8.Dir != DirInOut || !reflect.DeepEqual(r8.Shape, []int{2, 3}) {
		t.Fatal("R8 shape")
	}
	for i, v := range before.Reals {
		if v != 1.5*float64(i+1) || after.Reals[i] != 2*v {
			t.Fatal("R8 values")
		}
	}
	if !reflect.DeepEqual(by("R3").Lower, []int32{-1, 0, 1}) || !reflect.DeepEqual(by("R3").Shape, []int{2, 2, 2}) {
		t.Fatal("R3")
	}
	if d, _ := by("L4").BeforeData(); !reflect.DeepEqual(d.Logicals, []bool{true}) {
		t.Fatal("L4")
	}
	if d, _ := by("T").BeforeData(); string(d.Texts[0]) != "AB   " {
		t.Fatal("T")
	}
	if d, _ := by("C8").AfterData(); d.Kind != DataComplex || !reflect.DeepEqual(d.Reals, []float64{1, -2}) {
		t.Fatal("C8")
	}
	if d, _ := by("C16").AfterData(); !reflect.DeepEqual(d.Reals, []float64{3, 4, 5, 6}) {
		t.Fatal("C16")
	}
	if d, _ := by("TA").AfterData(); string(d.Texts[0]) != "xy   " || string(d.Texts[1]) != "zzzzz" {
		t.Fatal("TA")
	}
	if n := by("/BLK/N"); n.Dir != DirInOut {
		t.Fatal("BLK")
	}
	c2, err := r.NextCall()
	if err != nil || c2.Name != "SECOND" || c2.Number != 2 {
		t.Fatal("second call")
	}
	if c3, err := r.NextCall(); c3 != nil || err != nil {
		t.Fatal("end of file")
	}
}

func TestCaptureGoWriterMatchesGfortranBytes(t *testing.T) {
	file := oracleFile(t, "A")
	r, err := NewCaseReader(bytes.NewReader(file))
	if err != nil {
		t.Fatal(err)
	}
	out := EncodeHeader()
	for {
		c, err := r.NextCall()
		if err != nil {
			t.Fatal(err)
		}
		if c == nil {
			break
		}
		out = append(out, EncodeCall(c)...)
	}
	body := func(f []byte) []byte { return f[bytes.Index(f, []byte("data\n"))+5:] }
	if !bytes.Equal(body(out), body(file)) {
		t.Fatal("the bytes differ")
	}
	r, _ = NewCaseReader(bytes.NewReader(oracleFile(t, "B")))
	var numbers []uint32
	for c, _ := r.NextCall(); c != nil; c, _ = r.NextCall() {
		numbers = append(numbers, c.Number)
	}
	if !reflect.DeepEqual(numbers, []uint32{1, 3}) {
		t.Fatal(numbers)
	}
}

func f64Bytes(v ...float64) []byte {
	d := CaptureData{Kind: DataReal, Reals: v}
	b, _ := d.ToBytes(CapR8)
	return b
}

// scaleCases makes a file of calls with one scalar input X and one output Y that equals 2*X.
func scaleCases(n int) []byte {
	file := EncodeHeader()
	for i := 1; i <= n; i++ {
		x := float64(i)
		file = append(file, EncodeCall(&Call{Name: "F", Number: uint32(i), Args: []CaptureArg{
			{Name: "X", Kind: CapR8, Dir: DirIn, ElemLen: 8, Before: f64Bytes(x)},
			{Name: "Y", Kind: CapR8, Dir: DirOut, ElemLen: 8, After: f64Bytes(2 * x)},
		}})...)
	}
	return file
}

func scalePort(wrongAt uint32) func(*Call) []NamedData {
	return func(c *Call) []NamedData {
		x, _ := c.Args[0].BeforeData()
		y := 2 * x.Reals[0]
		if c.Number == wrongAt {
			y += 0.5
		}
		return []NamedData{{Name: "Y", Data: CaptureData{Kind: DataReal, Reals: []float64{y}}}}
	}
}

func TestCaptureReplayReduceExtract(t *testing.T) {
	file := scaleCases(5)
	r, err := NewCaseReader(bytes.NewReader(file))
	if err != nil {
		t.Fatal(err)
	}
	rep, err := Replay(r, Tolerances{}, scalePort(0))
	if err != nil || !rep.Equal() || rep.Calls != 5 || !rep.Args[0].EqualBits ||
		!strings.HasPrefix(rep.ToText(), "calls: 5\nresult: equal within the tolerances\n") {
		t.Fatalf("%v %s", err, rep.ToText())
	}
	r, _ = NewCaseReader(bytes.NewReader(file))
	rep, err = Replay(r, Tolerances{}, scalePort(3))
	y := rep.Args[0]
	if err != nil || rep.Equal() || y.Name != "Y" || y.Outside != 1 || y.MaxAbsCall != 3 || y.MaxAbs != 0.5 ||
		!y.HasFirstBadCall || y.FirstBadCall != 3 || !strings.Contains(rep.ToText(), "argument Y:") {
		t.Fatalf("%v %s", err, rep.ToText())
	}
	if rel := (Tolerances{Default: Tolerance{Abs: new(float64)}, Args: map[string]Tolerance{"Y": {Abs: ptr(1)}}}); true {
		r, _ = NewCaseReader(bytes.NewReader(file))
		if rep, _ := Replay(r, rel, scalePort(3)); !rep.Equal() || rep.Args[0].EqualBits {
			t.Fatal("a tolerance for the name must accept the change")
		}
	}
	keep := Reduce(rep, 1)
	if !reflect.DeepEqual(keep, []uint32{1, 3, 5}) {
		t.Fatalf("keep %v", keep)
	}
	r, _ = NewCaseReader(bytes.NewReader(file))
	small, err := Extract(r, keep)
	if err != nil {
		t.Fatal(err)
	}
	r2, _ := NewCaseReader(bytes.NewReader(small))
	n := 0
	for c, _ := r2.NextCall(); c != nil; c, _ = r2.NextCall() {
		n++
	}
	if n != 3 {
		t.Fatalf("kept %d calls", n)
	}
}

func ptr(v float64) *float64 { return &v }

func TestCaptureMissingOutputIsBad(t *testing.T) {
	r, _ := NewCaseReader(bytes.NewReader(scaleCases(2)))
	rep, err := Replay(r, Tolerances{}, func(*Call) []NamedData { return nil })
	if err != nil || rep.Equal() || rep.Args[0].BadOutput != 2 {
		t.Fatalf("%v %s", err, rep.ToText())
	}
}

func TestCaptureInvalidInput(t *testing.T) {
	good := scaleCases(1)
	cases := map[string][]byte{
		"empty":      nil,
		"no header":  []byte("rmcase 1\ndata\n"),
		"bad first":  []byte("rmcase 2\nbyte-order little\ndata\n"),
		"big endian": []byte("rmcase 1\nbyte-order big\ndata\n"),
		"cut header": []byte("rmcase 1\nbyte-order little\n"),
		"long line":  append([]byte("rmcase 1\n"), bytes.Repeat([]byte("x"), 300)...),
		"bad tag":    append(EncodeHeader(), []byte("CALX")...),
		"short tag":  append(EncodeHeader(), []byte("CA")...),
		"cut call":   good[:len(good)-3],
		"cut name":   append(EncodeHeader(), []byte("CALL\xff\xff\x00\x00")...),
		"many args":  append(EncodeHeader(), []byte("CALL\x00\x00\x00\x00\x01\x00\x00\x00\xff\xff\xff\x00")...),
	}
	for name, data := range cases {
		r, err := NewCaseReader(bytes.NewReader(data))
		if err == nil {
			_, err = r.NextCall()
		}
		if err == nil {
			t.Errorf("%s: want an error", name)
			continue
		}
		if KindOf(err) != Mismatch {
			t.Errorf("%s: kind %v", name, KindOf(err))
		}
	}
	if _, err := (CaptureData{Kind: DataInt}).ToBytes(CapR8); err == nil {
		t.Error("data that does not fit the kind must fail")
	}
	if _, err := decodeCapture(CapR8, 8, []byte{1, 2, 3}); err == nil {
		t.Error("a bad byte count must fail")
	}
	r, _ := NewCaseReader(bytes.NewReader(good[:len(good)-3]))
	if _, err := Replay(r, Tolerances{}, scalePort(0)); err == nil {
		t.Error("replay of a cut file must fail")
	}
}

func TestCaptureExampleFileIfPresent(t *testing.T) {
	b, err := os.ReadFile("../examples/replay/cases.rmcase")
	if err != nil {
		t.Skip("no example file")
	}
	r, err := NewCaseReader(bytes.NewReader(b))
	if err != nil {
		t.Fatal(err)
	}
	if rep, err := Replay(r, Tolerances{}, func(*Call) []NamedData { return nil }); err != nil || rep.Calls != 5 {
		t.Fatalf("%v", err)
	}
}
