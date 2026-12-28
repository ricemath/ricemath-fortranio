<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** A writer of the records of an unformatted sequential file. */
final class RecordWriter
{
    private ?\FFI\CData $handle;

    /** Opens a writer. `$marker` is 4 or 8. */
    public function __construct(int $marker, Endian $endian)
    {
        $out = Native::ffi()->new('rm_fortranio_writer *');
        $d = Fortranio::detail();
        Fortranio::check(
            Native::ffi()->rm_fortranio_writer_new($marker, $endian->value, \FFI::addr($out), \FFI::addr($d)),
            $d,
        );
        $this->handle = $out;
    }

    private function open(): \FFI\CData
    {
        if ($this->handle === null) {
            throw new FortranIoException(ErrorKind::Library, 'handle', 0, 'the writer is closed');
        }
        return $this->handle;
    }

    /** Appends one record. */
    public function write(string $record): void
    {
        $handle = $this->open();
        $d = Fortranio::detail();
        Fortranio::check(
            Native::ffi()->rm_fortranio_writer_write($handle, Fortranio::bytes($record), strlen($record), \FFI::addr($d)),
            $d,
        );
    }

    /** Returns the bytes written so far. */
    public function bytes(): string
    {
        $handle = $this->open();
        return Fortranio::run(
            256,
            static fn ($b, $cap, $needed, $det) => Native::ffi()->rm_fortranio_writer_bytes($handle, $b, $cap, $needed, $det),
            false,
        );
    }

    /** Frees the writer. A second call does nothing. */
    public function close(): void
    {
        if ($this->handle !== null) {
            Native::ffi()->rm_fortranio_writer_free($this->handle);
            $this->handle = null;
        }
    }

    public function __destruct()
    {
        $this->close();
    }
}
