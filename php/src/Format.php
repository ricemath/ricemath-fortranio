<?php

declare(strict_types=1);

namespace RiceMath\FortranIo;

/** A parsed FORMAT. Call `close` when done; the destructor does it too. */
final class Format
{
    private ?\FFI\CData $handle;

    private function __construct(\FFI\CData $handle)
    {
        $this->handle = $handle;
    }

    /** Parses a FORMAT text such as `(I5,F8.3)`. */
    public static function parse(string $text): self
    {
        $out = Native::ffi()->new('rm_fortranio_format *');
        $d = Fortranio::detail();
        Fortranio::check(
            Native::ffi()->rm_fortranio_format_parse($text, strlen($text), \FFI::addr($out), \FFI::addr($d)),
            $d,
        );
        return new self($out);
    }

    private function open(): \FFI\CData
    {
        if ($this->handle === null) {
            throw new FortranIoException(ErrorKind::Library, 'handle', 0, 'the format is closed');
        }
        return $this->handle;
    }

    /** Frees the parsed FORMAT. A second call does nothing. */
    public function close(): void
    {
        if ($this->handle !== null) {
            Native::ffi()->rm_fortranio_format_free($this->handle);
            $this->handle = null;
        }
    }

    public function __destruct()
    {
        $this->close();
    }

    /**
     * Reads values from records joined by newlines. `$start` gives the kind of each value.
     *
     * @param list<Value> $start
     * @return list<Value>
     */
    public function read(string $records, array $start): array
    {
        $handle = $this->open();
        [$native, $keep] = Fortranio::nativeValues($start);
        $d = Fortranio::detail();
        Fortranio::check(
            Native::ffi()->rm_fortranio_format_read(
                $handle,
                $records,
                strlen($records),
                $native,
                count($start),
                \FFI::addr($d),
            ),
            $d,
        );
        $values = Fortranio::fromNative($native, $start);
        unset($keep);
        return $values;
    }

    /**
     * Writes values. Returns the records, each ended by a newline.
     *
     * @param list<Value> $values
     */
    public function write(array $values): string
    {
        $handle = $this->open();
        [$native, $keep] = Fortranio::nativeValues($values);
        $n = count($values);
        $text = Fortranio::run(
            256,
            static fn ($b, $cap, $needed, $det) => Native::ffi()->rm_fortranio_format_write(
                $handle,
                $native,
                $n,
                $b,
                $cap,
                $needed,
                $det,
            ),
        );
        unset($keep);
        return $text;
    }
}
