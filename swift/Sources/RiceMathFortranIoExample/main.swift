import RiceMathFortranIo

print(try Fortranio.parseRealFree("1.5D-3"))
let format = try Format("(I5,F8.3)")
print(try format.write([.int4(42), .real8(3.14159)]), terminator: "")
do {
    _ = try Fortranio.parseRealFree("abc")
} catch let error as FortranioError {
    print(error.kind, error.arg, error.position)
}
