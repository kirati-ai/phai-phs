<?php

declare(strict_types=1);

namespace App\Modules\Sales\Api;

use App\Core\Get;

final class OrderController
{
    #[Get('/api/orders/{no}')]
    public function show(string $no): string
    {
        return "order $no";
    }

    public function helper(): void
    {
    }
}
