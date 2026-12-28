<?php

declare(strict_types=1);

namespace RiceMath\FluidNetwork;

/** The kind of an error. The values are the codes of the C library; Library is a load fault. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case Singular = 2;
    case NoConvergence = 3;
    case NoValue = 4;
    case Parse = 5;
    case NullPointer = 6;
    case Panic = 7;
    case UnknownError = 8;
    case Library = 100;
}
