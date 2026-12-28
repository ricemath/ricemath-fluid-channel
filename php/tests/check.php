<?php

declare(strict_types=1);

// Small helpers for the plain test programs: a failure ends the program with exit code 1.
require_once __DIR__ . '/autoload.php';

function fail(string $message): never
{
    fwrite(STDERR, "FAIL: $message\n");
    exit(1);
}

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $text, string $file, int $line): never {
    fail("PHP message $text at $file:$line");
});
