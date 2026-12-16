import { appendFileSync, existsSync, readFileSync, writeFileSync } from 'node:fs';
import { parseAppetite } from './Appetite.js';
import { Guest } from './Guest.js';
import type { GuestRepository } from './GuestRepository.js';

export const HEADER = 'name;appetite;vegetarian';

/**
 * Stocke les convives dans un fichier CSV séparé par des points-virgules :
 *
 * ```
 * name;appetite;vegetarian
 * Alice;HEARTY;false
 * ```
 */
export class CsvGuestRepository implements GuestRepository {
  constructor(private readonly filePath: string) {}

  findAll(): Guest[] {
    if (!existsSync(this.filePath)) {
      return [];
    }
    return readFileSync(this.filePath, 'utf8')
      .split('\n')
      .slice(1)
      .filter((line) => line.trim() !== '')
      .map(parse);
  }

  save(guest: Guest): void {
    if (!existsSync(this.filePath)) {
      writeFileSync(this.filePath, `${HEADER}\n`);
    }
    appendFileSync(this.filePath, `${guest.name};${guest.appetite};${guest.vegetarian}\n`);
  }
}

function parse(line: string): Guest {
  const [name, appetite, vegetarian] = line.trim().split(';');
  return new Guest(name, parseAppetite(appetite), vegetarian === 'true');
}
