// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources.

package com.ricemath.conv.kotlin

/** One peak found in a curve (double precision); read it by field name. */
typealias Peak = com.ricemath.conv.Peak

/** One peak found in a curve (single precision); read it by field name. */
typealias PeakF32 = com.ricemath.conv.PeakF32

/** The error that every call throws when the library rejects an argument. */
typealias ConvException = com.ricemath.conv.ConvException

/** The kind of an error: `error.kind()` gives one of these. */
typealias ConvErrorKind = com.ricemath.conv.ConvException.Kind
