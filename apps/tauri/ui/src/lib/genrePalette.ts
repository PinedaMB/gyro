export const GENRE_PALETTE = [
  "#10b981",
  "#e66100",
  "#3584e4",
  "#9141ac",
  "#2ec27e",
  "#e11d48",
  "#c061cb",
  "#eab308",
  "#00b4d8",
  "#625df5",
] as const;

export const STATION_PALETTE = [
  "#e05263",
  "#10b981",
  "#9141ac",
  "#c061cb",
  "#e66100",
  "#3584e4",
] as const;

export const MOOD_KEYWORDS = [
  "chill",
  "christmas",
  "commute",
  "energize",
  "feel good",
  "focus",
  "gaming",
  "hanukkah",
  "holiday",
  "party",
  "pride",
  "romance",
  "sad",
  "sleep",
  "workout",
  "calma",
  "concentración",
  "concentracion",
  "dormir",
  "ejercicio",
  "energía",
  "energia",
  "entrenamiento",
  "fiesta",
  "navidad",
  "relax",
  "romántico",
  "romantico",
  "sentirse bien",
  "transporte",
  "triste",
  "viaje",
] as const;

export function isMoodGenre(name: string): boolean {
  const lower = name.toLowerCase();
  return MOOD_KEYWORDS.some((m) => lower.includes(m));
}

export const GENRE_CARD_GRADIENTS: readonly (readonly [string, string])[] = [
  ["#525d6e", "#363e4a"],
  ["#5c5c61", "#3b3b40"],
  ["#4d3b66", "#312445"],
  ["#6e503d", "#483326"],
  ["#666047", "#433f2d"],
  ["#524566", "#352c45"],
  ["#46484d", "#2c2e33"],
  ["#334d6b", "#20334a"],
  ["#295938", "#1a3b24"],
  ["#5e2d2d", "#3d1c1c"],
  ["#4b6150", "#304034"],
  ["#695d32", "#453d1f"],
] as const;

export function gradientForGenre(name: string): readonly [string, string] {
  let h = 2166136261;
  for (let i = 0; i < name.length; i++) {
    h ^= name.toLowerCase().charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return GENRE_CARD_GRADIENTS[Math.abs(h) % GENRE_CARD_GRADIENTS.length];
}

export function colorForGenre(name: string): string {
  let h = 2166136261;
  for (let i = 0; i < name.length; i++) {
    h ^= name.toLowerCase().charCodeAt(i);
    h = Math.imul(h, 16777619);
  }
  return GENRE_PALETTE[Math.abs(h) % GENRE_PALETTE.length];
}
