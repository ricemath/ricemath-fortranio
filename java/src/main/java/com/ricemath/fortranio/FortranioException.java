package com.ricemath.fortranio;

/** Thrown when the C library rejects an input or an argument. */
public final class FortranioException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** The error kind. */
    private final ErrorKind kind;
    /** The byte offset in the input. */
    private final long position;
    /** The name of the argument at fault. */
    private final String arg;
    /** The explanation. */
    private final String reason;

    /**
     * Creates an error.
     *
     * @param kind the error kind
     * @param position byte offset in the input, 0 when it does not apply
     * @param arg the name of the argument at fault, may be empty
     * @param reason a short explanation
     */
    public FortranioException(ErrorKind kind, long position, String arg, String reason) {
        super(kind + " (" + arg + " at " + position + "): " + reason);
        this.kind = kind;
        this.position = position;
        this.arg = arg;
        this.reason = reason;
    }

    /**
     * Returns the error kind.
     *
     * @return the kind
     */
    public ErrorKind kind() {
        return kind;
    }

    /**
     * Returns the byte offset in the input.
     *
     * @return the offset, 0 when it does not apply
     */
    public long position() {
        return position;
    }

    /**
     * Returns the name of the argument at fault.
     *
     * @return the name, may be empty
     */
    public String arg() {
        return arg;
    }

    /**
     * Returns the explanation.
     *
     * @return the reason text
     */
    public String reason() {
        return reason;
    }
}
