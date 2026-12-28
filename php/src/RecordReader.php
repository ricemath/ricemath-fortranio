<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** A reader of the records of an unformatted sequential file. */
final class RecordReader
{
    private ?\FFI\CData $handle;

    /** Opens a reader on a copy of `$data`. `$marker` is 4 or 8. */
    public function __construct(string $data, int $marker, Endian $endian)
    {
        $out = Native::ffi()->new('rm_fortranio_records *');
        $d = Fortranio::detail();
        Fortranio::check(
            Native::ffi()->rm_fortranio_records_new(
                Fortranio::bytes($data),
                strlen($data),
                $marker,
                $endian->value,
                \FFI::addr($out),
                \FFI::addr($d),
            ),
            $d,
        );
        $this->handle = $out;
    }

    /** Returns the next record, or null at the end of the data. */
    public function next(): ?string
    {
        if ($this->handle === null) {
            throw new FortranIoException(ErrorKind::Library, 'handle', 0, 'the reader is closed');
        }
        $ffi = Native::ffi();
        $cap = 256;
        while (true) {
            $buf = $ffi->new('uint8_t[' . $cap . ']');
            $needed = $ffi->new('size_t');
            $has = $ffi->new('int32_t');
            $d = Fortranio::detail();
            $status = $ffi->rm_fortranio_records_next(
                $this->handle,
                $buf,
                $cap,
                \FFI::addr($needed),
                \FFI::addr($has),
                \FFI::addr($d),
            );
            $need = (int) $needed->cdata;
            if ($status === ErrorKind::Length->value && $need > $cap) {
                $cap = $need;
                continue;
            }
            Fortranio::check($status, $d);
            if ($has->cdata === 0) {
                return null;
            }
            return $need === 0 ? '' : \FFI::string($buf, $need);
        }
    }

    /** Frees the reader. A second call does nothing. */
    public function close(): void
    {
        if ($this->handle !== null) {
            Native::ffi()->rm_fortranio_records_free($this->handle);
            $this->handle = null;
        }
    }

    public function __destruct()
    {
        $this->close();
    }
}
