<?php

declare(strict_types=1);

namespace Raclette;

/**
 * Stocke les convives dans un fichier CSV séparé par des points-virgules :
 *
 *     name;appetite;vegetarian
 *     Alice;HEARTY;false
 */
final class CsvGuestRepository implements GuestRepository
{
    public const HEADER = 'name;appetite;vegetarian';

    public function __construct(private readonly string $filePath)
    {
    }

    public function findAll(): array
    {
        if (!file_exists($this->filePath)) {
            return [];
        }
        $lines = file($this->filePath, FILE_IGNORE_NEW_LINES | FILE_SKIP_EMPTY_LINES);

        return array_map(self::parse(...), array_slice($lines, 1));
    }

    public function save(Guest $guest): void
    {
        if (!file_exists($this->filePath)) {
            file_put_contents($this->filePath, self::HEADER . "\n");
        }
        $line = sprintf("%s;%s;%s\n", $guest->name, $guest->appetite->value, $guest->vegetarian ? 'true' : 'false');
        file_put_contents($this->filePath, $line, FILE_APPEND);
    }

    private static function parse(string $line): Guest
    {
        [$name, $appetite, $vegetarian] = explode(';', trim($line));

        return new Guest($name, Appetite::from($appetite), $vegetarian === 'true');
    }
}
