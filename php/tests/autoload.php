<?php

declare(strict_types=1);

// Load the classes of the package without Composer.
spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\FluidChannel\\';
    if (str_starts_with($class, $prefix)) {
        require __DIR__ . '/../src/' . substr($class, strlen($prefix)) . '.php';
    }
});
