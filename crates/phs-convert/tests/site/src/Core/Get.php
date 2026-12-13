<?php

declare(strict_types=1);

namespace App\Core;

#[\Attribute(\Attribute::TARGET_METHOD)]
final class Get
{
    public function __construct(public string $path)
    {
    }
}
