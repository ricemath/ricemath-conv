<?php

declare(strict_types=1);

namespace RiceMath\Conv;

/** The kind of a failure. The first five values are the kinds of the C library. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NoValue = 2;
    case NullPointer = 3;
    case Panic = 4;
    case UnknownError = 5;
    /** The C library could not be loaded. */
    case LibraryNotFound = 100;
}
