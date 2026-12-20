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

export const slotLabel = (key: string) => SLOTS.find(([k]) => k === key)?.[1] ?? key;

const rarities: Record<string, string> = {
  normal: '일반',
  magic: '마법',
  rare: '희귀',
  unique: '고유'
};

export const rarityLabel = (rarity: string) => rarities[rarity] ?? rarity;
