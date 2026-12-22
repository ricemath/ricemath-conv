package com.ricemath.conv;

/** A failure reported by the native convolution library. */
public final class ConvException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Native error categories, in C ABI order. */
    public enum Kind {
        /** Success. */ OK,
        /** An argument is invalid. */ INVALID_INPUT,
        /** A result cannot be represented. */ NO_VALUE,
        /** A pointer is null. */ NULL_POINTER,
        /** A native panic was caught. */ PANIC,
        /** An unknown error. */ UNKNOWN_ERROR
    }

    /** The complete caller-owned C error detail, copied before the arena closes.
     *
     * @param code encoded kind and argument position
     *
     * @param set bit mask: expected=1, found=2, index=4, expectedValue=8, foundValue=16
     *
     * @param expected expected unsigned integer bits
     *
     * @param found actual unsigned integer bits
     *
     * @param index unsigned index bits
     *
     * @param expectedValue expected floating value
     *
     * @param foundValue actual floating value
     *
     * @param field argument name
     *
     * @param reason error explanation
     */
    public record Detail(int code, int set, long expected, long found, long index,
                         double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {}
    /** Error category. */
    private final Kind kind;
    /** Serialized native detail. */
    private final Detail detail;

    ConvException(Detail detail) {
        super(kindOf(detail.code()) + " " + detail.field() + ": " + detail.reason()
            + " [" + detail + "]");
        this.kind = kindOf(detail.code());
        this.detail = detail;
    }

    static Kind kindOf(int code) {
        int k = code & 255;
        return k < Kind.values().length ? Kind.values()[k] : Kind.UNKNOWN_ERROR;
    }

    /** Returns the error category.
     * @return category */
    public Kind kind() { return kind; }
    /** Returns all native detail fields.
     * @return copied detail */
    public Detail detail() { return detail; }
    /** Returns the one-based native argument position.
     * @return position, or zero */
    public int position() { return detail.code() >>> 8; }
}
