/** The words the screens use for the app's internal values. */
export const SLOTS: [string, string][] = [
  ['weapon', '무기'],
  ['ring1', '반지 1'],
  ['ring2', '반지 2'],
  ['amulet', '목걸이'],
  ['belt', '허리띠'],
  ['helmet', '투구'],
  ['body', '갑옷'],
  ['gloves', '장갑'],
  ['boots', '장화'],
  ['shield', '방패']
];

const weapons = ['bow', 'crossbow', 'mace1', 'mace2', 'quarterstaff', 'spear', 'wand', 'staff', 'sceptre'];

/** Where an item of this kind can be registered as worn. */
export function equipSlots(itemSlot: string | null): string[] {
  if (!itemSlot) return [];
  if (weapons.includes(itemSlot)) return ['weapon'];
  if (itemSlot === 'ring') return ['ring1', 'ring2'];
  return SLOTS.some(([k]) => k === itemSlot) ? [itemSlot] : [];
}

export const slotLabel =(key: string) => SLOTS.find(([k]) => k === key)?.[1] ?? key;

const rarities: Record<string, string> = {
  normal: '일반',
  magic: '마법',
  rare: '희귀',
  unique: '고유'
};

export const rarityLabel = (rarity: string) => rarities[rarity] ?? rarity;
