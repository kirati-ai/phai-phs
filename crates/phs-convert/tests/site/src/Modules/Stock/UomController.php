<?php

declare(strict_types=1);

namespace App\Modules\Stock;

use App\Core\Get;
use App\Core\View;

final class UomController
{
    #[Get('/api/uoms')]
    public function index(): string
    {
        return json_encode(['title' => t('stock.uoms'), 'items' => ['kg', 'g']], JSON_UNESCAPED_UNICODE);
    }

    #[Get('/stock/{id}')]
    public function show(string $id): string
    {
        return View::render('stock/show', ['id' => $id, 'title' => 'ทับ', 'rows' => [1, 2]]);
    }
}
