// Tema wallpaper & Cosmic Violet.
//
// Wallpaper berasal dari berkas yang disediakan pengguna sendiri dan
// disimpan di public/themes/<slug>.svg (JPEG base64 tersemat, lossless). Setiap tema mendefinisikan warna
// aksen yang diambil dari gambarnya, warna panel kaca (glass), kekuatan
// lapisan penggelap (overlay) dan titik fokus (background-position)
// supaya subjek gambar tidak terpotong janggal oleh sidebar.

export interface WallpaperTheme {
  id: string;
  /** Nama tampilan di galeri tema. */
  name: string;
  /** Label pendek untuk rail kiri yang sempit. */
  shortName: string;
  image: string;
  accent: string;
  accentHover: string;
  /** Triplet RGB panel kaca, mis. "27, 17, 58" untuk rgba(). */
  panelRgb: string;
  /** Kekuatan lapisan penggelap di atas wallpaper (0..1). */
  overlay: number;
  /** Titik fokus wallpaper (CSS background-position). */
  position: string;
  /** Titik fokus khusus layar portrait (HP): crop cover hanya menampilkan
   *  ~26% lebar gambar, jadi subjek harus digeser ke tengah potongan. */
  positionMobile?: string;
  text: string;
  textSub: string;
  textMuted: string;
}

export const WALLPAPER_THEMES: WallpaperTheme[] = [
  {
    id: "sakura-taman",
    name: "Sakura Taman",
    shortName: "Sakura",
    image: "/themes/sakura-taman.svg",
    accent: "#d6567f",
    accentHover: "#b83a63",
    panelRgb: "58, 32, 44",
    overlay: 0.44,
    position: "50% 50%",
    positionMobile: "50% 50%",
    text: "#fff5f8",
    textSub: "#f3d3de",
    textMuted: "#ddaec0",
  },
  {
    id: "pantai-biru",
    name: "Pantai Biru",
    shortName: "Pantai",
    image: "/themes/pantai-biru.svg",
    accent: "#0284c7",
    accentHover: "#0369a1",
    panelRgb: "8, 47, 73",
    overlay: 0.42,
    // Wajah karakter close-up di kanan atas: fokus mentok kanan supaya
    // wajah bergeser ke area stage, tidak tertutup sidebar.
    position: "100% 15%",
    positionMobile: "66% 20%",
    text: "#f0f9ff",
    textSub: "#bae6fd",
    textMuted: "#7dd3fc",
  },
  {
    id: "penjaga-kabut",
    name: "Penjaga Kabut",
    shortName: "Kabut",
    image: "/themes/penjaga-kabut.svg",
    accent: "#a8b0bc",
    accentHover: "#8b95a5",
    panelRgb: "24, 26, 30",
    overlay: 0.35,
    position: "68% 50%",
    positionMobile: "88% 50%",
    text: "#f4f4f5",
    textSub: "#d4d4d8",
    textMuted: "#a1a1aa",
  },
  {
    id: "mata-sakura",
    name: "Mata Sakura",
    shortName: "Mata Sakura",
    image: "/themes/mata-sakura.svg",
    accent: "#ec4899",
    accentHover: "#db2777",
    panelRgb: "59, 18, 38",
    overlay: 0.42,
    // Mata di sepertiga atas gambar.
    position: "50% 36%",
    positionMobile: "50% 36%",
    text: "#fdf2f8",
    textSub: "#fbcfe8",
    textMuted: "#f9a8d4",
  },
  {
    id: "torii-berkabut",
    name: "Torii Berkabut",
    shortName: "Torii",
    image: "/themes/torii-berkabut.svg",
    accent: "#4c9a5f",
    accentHover: "#3f7a4e",
    panelRgb: "22, 38, 28",
    overlay: 0.42,
    position: "50% 50%",
    positionMobile: "34% 50%",
    text: "#f0fdf4",
    textSub: "#bbf7d0",
    textMuted: "#86c79b",
  },
  {
    id: "hiu-samudra",
    name: "Hiu Samudra",
    shortName: "Hiu",
    image: "/themes/hiu-samudra.svg",
    accent: "#14b8a6",
    accentHover: "#0d9488",
    panelRgb: "6, 42, 48",
    overlay: 0.34,
    // Siluet hiu di kanan; panel kiri tetap terbaca.
    position: "68% 50%",
    positionMobile: "80% 50%",
    text: "#f0fdfa",
    textSub: "#99f6e4",
    textMuted: "#5ec8bb",
  },
  {
    id: "gua-kristal-ungu",
    name: "Gua Kristal Ungu",
    shortName: "Kristal",
    image: "/themes/gua-kristal-ungu.svg",
    accent: "#8b5cf6",
    accentHover: "#7c3aed",
    panelRgb: "27, 17, 58",
    overlay: 0.34,
    position: "50% 50%",
    positionMobile: "50% 50%",
    text: "#f4f0ff",
    textSub: "#c9bcf0",
    textMuted: "#a794d6",
  },
  {
    id: "gadis-toska",
    name: "Gadis Toska",
    shortName: "Toska",
    image: "/themes/gadis-toska.svg",
    accent: "#06b6d4",
    accentHover: "#0891b2",
    panelRgb: "8, 47, 58",
    overlay: 0.4,
    // Wajah di tengah-kanan atas.
    position: "64% 28%",
    positionMobile: "57% 28%",
    text: "#ecfeff",
    textSub: "#a5f3fc",
    textMuted: "#67c7d8",
  },
  {
    id: "kimono-ungu",
    name: "Kimono Ungu",
    shortName: "Kimono",
    image: "/themes/kimono-ungu.svg",
    accent: "#a855f7",
    accentHover: "#9333ea",
    panelRgb: "38, 18, 64",
    overlay: 0.36,
    // Karakter di kanan gambar.
    position: "74% 30%",
    positionMobile: "88% 30%",
    text: "#faf5ff",
    textSub: "#e9d5ff",
    textMuted: "#c4a3e8",
  },
  {
    id: "sayap-putih",
    name: "Sayap Putih",
    shortName: "Sayap Putih",
    image: "/themes/sayap-putih.svg",
    accent: "#cbd5e1",
    accentHover: "#94a3b8",
    panelRgb: "30, 32, 38",
    overlay: 0.48,
    position: "38% 50%",
    positionMobile: "23% 50%",
    text: "#f8fafc",
    textSub: "#e2e8f0",
    textMuted: "#b6c2d2",
  },
  {
    id: "sayap-hitam",
    name: "Sayap Hitam",
    shortName: "Sayap Hitam",
    image: "/themes/sayap-hitam.svg",
    accent: "#a1a1aa",
    accentHover: "#71717a",
    panelRgb: "18, 18, 22",
    overlay: 0.38,
    position: "50% 50%",
    positionMobile: "53% 50%",
    text: "#fafafa",
    textSub: "#d4d4d8",
    textMuted: "#a1a1aa",
  },
];

/** Tema Cosmic Violet murni CSS (nebula gradien + bintang), tanpa gambar. */
export const COSMIC_THEME: Omit<WallpaperTheme, "image" | "position"> = {
  id: "cosmic",
  name: "Cosmic Violet",
  shortName: "Cosmic",
  accent: "#8b5cf6",
  accentHover: "#7c3aed",
  panelRgb: "30, 20, 64",
  overlay: 0.3,
  text: "#f4f0ff",
  textSub: "#c9bcf0",
  textMuted: "#a794d6",
};

export function isWallpaperMode(mode: string): boolean {
  return mode.startsWith("wallpaper:");
}

export function wallpaperModeId(mode: string): string {
  return isWallpaperMode(mode) ? mode.slice("wallpaper:".length) : "";
}

export function getWallpaperTheme(id: string): WallpaperTheme | null {
  return WALLPAPER_THEMES.find((theme) => theme.id === id) ?? null;
}

export function isValidThemeMode(raw: string | null): boolean {
  if (raw === "system" || raw === "light" || raw === "dark" || raw === "cosmic") {
    return true;
  }
  if (raw && isWallpaperMode(raw)) {
    return getWallpaperTheme(wallpaperModeId(raw)) !== null;
  }
  return false;
}
