<?php

declare(strict_types=1);

namespace RiceMath\FluidChannel;

/** The kind of a failed call. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case OutOfRange = 2;
    case NoValue = 3;
    case NoConvergence = 4;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;
    case LibraryNotFound = 100;
}
