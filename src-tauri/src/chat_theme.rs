// "Samakan background chat": tema wallpaper yang dipilih di Pengaturan juga
// diterapkan sebagai background WebView chat Muse, supaya shell aplikasi dan
// area chat memakai wallpaper yang sama (sekali klik, dua-duanya ganti).
//
// Polanya menggeneralisasi override tema Hark yang sudah ada
// (build_hark_theme_override_js di session_manager.rs): script injeksi
// memasang <style> + overlay wallpaper, memindai backdrop fullscreen/edge-band
// yang opak lalu memaksanya transparan, dan menerapkan ulang lewat
// MutationObserver saat SPA Muse berubah. Hanya untuk akun Muse; Hark punya
// override sendiri dan tidak disentuh di sini.

struct ChatThemeDef {
  id: &'static str,
  overlay: f64,
  panel_rgb: (u8, u8, u8),
  accent: &'static str,
  position: &'static str,
  position_mobile: &'static str,
  image_svg: Option<&'static str>,
}

// Nilai overlay/panel/aksen/titik fokus disamakan dengan src/themes.ts.
// Gambar diambil dari sumber tunggal public/themes/<slug>.svg: JPEG asli
// tersemat sebagai base64 di dalam SVG teks (lossless, bisa di-push sebagai
// teks); payload-nya diekstrak untuk injeksi background chat.
const DEFS: &[ChatThemeDef] = &[
  ChatThemeDef { id: "sakura-taman", overlay: 0.44, panel_rgb: (58, 32, 44), accent: "#d6567f", position: "50% 50%", position_mobile: "50% 50%", image_svg: Some(include_str!("../../public/themes/sakura-taman.svg")) },
  ChatThemeDef { id: "pantai-biru", overlay: 0.42, panel_rgb: (8, 47, 73), accent: "#0284c7", position: "100% 15%", position_mobile: "66% 20%", image_svg: Some(include_str!("../../public/themes/pantai-biru.svg")) },
  ChatThemeDef { id: "penjaga-kabut", overlay: 0.35, panel_rgb: (24, 26, 30), accent: "#a8b0bc", position: "68% 50%", position_mobile: "88% 50%", image_svg: Some(include_str!("../../public/themes/penjaga-kabut.svg")) },
  ChatThemeDef { id: "mata-sakura", overlay: 0.42, panel_rgb: (59, 18, 38), accent: "#ec4899", position: "50% 36%", position_mobile: "50% 36%", image_svg: Some(include_str!("../../public/themes/mata-sakura.svg")) },
  ChatThemeDef { id: "torii-berkabut", overlay: 0.42, panel_rgb: (22, 38, 28), accent: "#4c9a5f", position: "50% 50%", position_mobile: "34% 50%", image_svg: Some(include_str!("../../public/themes/torii-berkabut.svg")) },
  ChatThemeDef { id: "hiu-samudra", overlay: 0.34, panel_rgb: (6, 42, 48), accent: "#14b8a6", position: "68% 50%", position_mobile: "80% 50%", image_svg: Some(include_str!("../../public/themes/hiu-samudra.svg")) },
  ChatThemeDef { id: "gua-kristal-ungu", overlay: 0.34, panel_rgb: (27, 17, 58), accent: "#8b5cf6", position: "50% 50%", position_mobile: "50% 50%", image_svg: Some(include_str!("../../public/themes/gua-kristal-ungu.svg")) },
  ChatThemeDef { id: "gadis-toska", overlay: 0.40, panel_rgb: (8, 47, 58), accent: "#06b6d4", position: "64% 28%", position_mobile: "57% 28%", image_svg: Some(include_str!("../../public/themes/gadis-toska.svg")) },
  ChatThemeDef { id: "kimono-ungu", overlay: 0.36, panel_rgb: (38, 18, 64), accent: "#a855f7", position: "74% 30%", position_mobile: "88% 30%", image_svg: Some(include_str!("../../public/themes/kimono-ungu.svg")) },
  ChatThemeDef { id: "sayap-putih", overlay: 0.48, panel_rgb: (30, 32, 38), accent: "#cbd5e1", position: "38% 50%", position_mobile: "23% 50%", image_svg: Some(include_str!("../../public/themes/sayap-putih.svg")) },
  ChatThemeDef { id: "sayap-hitam", overlay: 0.38, panel_rgb: (18, 18, 22), accent: "#a1a1aa", position: "50% 50%", position_mobile: "53% 50%", image_svg: Some(include_str!("../../public/themes/sayap-hitam.svg")) },
  // Cosmic Violet: versi gradien CSS, tanpa gambar.
  ChatThemeDef { id: "cosmic", overlay: 0.30, panel_rgb: (30, 20, 64), accent: "#8b5cf6", position: "50% 50%", position_mobile: "50% 50%", image_svg: None },
];

fn def_for_mode(mode: &str) -> Option<&'static ChatThemeDef> {
  let id = if mode == "cosmic" {
    "cosmic"
  } else {
    mode.strip_prefix("wallpaper:")?
  };
  DEFS.iter().find(|def| def.id == id)
}

/// Warna latar native WebView (anti-flicker) saat sinkronisasi aktif.
pub fn chat_theme_bg_rgb(mode: &str, sync_enabled: bool) -> Option<(u8, u8, u8)> {
  if !sync_enabled {
    return None;
  }
  def_for_mode(mode).map(|def| def.panel_rgb)
}

/// Ekstrak data URI JPEG dari SVG tema. Format SVG-nya kita hasilkan sendiri
/// (satu <image href="data:image/jpeg;base64,..."/>), tapi parsing tetap
/// defensif: payload harus base64 murni, kalau tidak, anggap tidak ada gambar
/// (injeksi jatuh ke gradien warna tema).
fn extract_jpeg_data_uri(svg: &str) -> Option<String> {
  const MARKER: &str = "data:image/jpeg;base64,";
  let start = svg.find(MARKER)? + MARKER.len();
  let payload: String = svg[start..]
    .chars()
    .take_while(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '/' | '='))
    .collect();
  if payload.is_empty() || payload.len() % 4 != 0 {
    return None;
  }
  Some(format!("{MARKER}{payload}"))
}

fn config_json(mode: &str, sync_enabled: bool) -> String {
  let Some(def) = def_for_mode(mode).filter(|_| sync_enabled) else {
    return "null".to_string();
  };
  let image = def
    .image_svg
    .and_then(extract_jpeg_data_uri);
  serde_json::json!({
    "id": def.id,
    "image": image,
    "overlay": def.overlay,
    "panel": format!("{}, {}, {}", def.panel_rgb.0, def.panel_rgb.1, def.panel_rgb.2),
    "accent": def.accent,
    "position": def.position,
    "positionMobile": def.position_mobile,
  })
  .to_string()
}

/// Script injeksi lengkap: memasang window.__maamApplyChatTheme (idempoten)
/// lalu langsung menerapkan konfigurasi tema saat ini. Dipakai sebagai
/// initialization_script desktop/mobile dan sebagai eval live-update.
pub fn build_chat_theme_js(mode: &str, sync_enabled: bool) -> String {
  INSTALLER_JS.replace("__MAAM_CHAT_THEME_CFG__", &config_json(mode, sync_enabled))
}

const INSTALLER_JS: &str = r#"(() => {
  const STYLE_ID = '__maam_chat_theme';
  const ATTR = 'data-maam-chat-bg';
  const HIDE_ATTR = 'data-maam-chat-hide';
  const BUBBLE_ATTR = 'data-maam-chat-bubble';
  const FALLBACK_CLASS = '__maam-chat-theme-fallback';

  if (!window.__maamChatThemeInstalled) {
    window.__maamChatThemeInstalled = true;
    let cfg = null;
    let observer = null;
    let scanTimer = null;

    const isMuseHost = () => {
      const host = (location.hostname || '').toLowerCase();
      return host === 'muse.ai' || host.endsWith('.muse.ai');
    };

    const gradientCss = () => {
      if (!cfg) return 'none';
      const panel = 'rgb(' + cfg.panel + ')';
      return 'radial-gradient(120% 90% at 80% 0%, ' + cfg.accent + '55 0%, transparent 55%),' +
        'radial-gradient(100% 80% at 10% 100%, ' + cfg.accent + '33 0%, transparent 50%),' +
        'linear-gradient(160deg, ' + panel + ' 0%, #0b0b12 100%)';
    };

    const wallpaperCss = () => {
      if (!cfg) return 'none';
      const scrim = 'linear-gradient(rgba(5,5,10,' + cfg.overlay + '), rgba(5,5,10,' + cfg.overlay + '))';
      if (cfg.image && !document.documentElement.classList.contains(FALLBACK_CLASS)) {
        return scrim + ', url("' + cfg.image + '")';
      }
      return scrim + ', ' + gradientCss();
    };

    // Warna bubble Varian D: kaca jenuh dari aksen tema dicampur panel.
    // Aksen terang (mis. Sayap Putih #cbd5e1) digelapkan sampai luminansinya
    // cukup rendah supaya teks putih semibold tetap kontras di semua tema.
    const bubbleBgCss = () => {
      const panel = cfg.panel.split(',').map((v) => parseFloat(v) || 0);
      const hex = (cfg.accent || '').replace('#', '');
      let accent = panel;
      if (/^[0-9a-f]{6}$/i.test(hex)) {
        accent = [0, 2, 4].map((i) => parseInt(hex.slice(i, i + 2), 16));
      }
      let rgb = accent.map((v, i) => v * 0.58 + panel[i] * 0.42);
      const luminance = (c) => c.reduce((sum, v, i) => {
        const s = v / 255;
        const lin = s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
        return sum + lin * [0.2126, 0.7152, 0.0722][i];
      }, 0);
      for (let guard = 0; guard < 24 && luminance(rgb) > 0.16; guard += 1) {
        rgb = rgb.map((v) => v * 0.88);
      }
      return 'rgba(' + rgb.map((v) => Math.round(v)).join(', ') + ', 0.78)';
    };

    const ensureStyle = () => {
      if (!cfg) return;
      let st = document.getElementById(STYLE_ID);
      if (!st) {
        st = document.createElement('style');
        st.id = STYLE_ID;
        (document.head || document.documentElement).appendChild(st);
      }
      const bg = wallpaperCss();
      const css =
        'html { background-color: rgb(' + cfg.panel + ') !important; }' +
        'html, body { background-image: ' + bg + ' !important;' +
        ' background-size: cover !important; background-repeat: no-repeat !important;' +
        ' background-position: ' + cfg.position + ' !important;' +
        ' background-attachment: fixed !important; }' +
        '@media (max-width: 640px) { html, body { background-position: ' + cfg.positionMobile + ' !important; } }' +
        '[' + ATTR + '="1"] { background: transparent !important;' +
        ' background-color: transparent !important; background-image: none !important;' +
        ' box-shadow: none !important; }' +
        '[' + HIDE_ATTR + '="1"] { opacity: 0 !important; }' +
        // Bubble pesan Varian D (pilihan Fai, semua tema): kaca jenuh
        // mengikuti aksen tema + teks putih semibold rounded. Setelah tab
        // ditutup/dibuka lagi Muse kadang merender bubble transparan di
        // atas wallpaper sinkron, jadi background-nya dipaksa di sini.
        '[' + BUBBLE_ATTR + '="1"] { background: ' + bubbleBgCss() + ' !important;' +
        ' background-image: none !important;' +
        ' -webkit-backdrop-filter: blur(14px) saturate(1.35) !important;' +
        ' backdrop-filter: blur(14px) saturate(1.35) !important;' +
        ' box-shadow: inset 0 0 0 1px rgba(255,255,255,0.14), 0 4px 24px rgba(0,0,0,0.28) !important; }' +
        '[' + BUBBLE_ATTR + '="1"],' +
        ' [' + BUBBLE_ATTR + '="1"] *:not(pre, pre *, code, code *, kbd, kbd *, samp, samp *) {' +
        ' color: #fff !important; font-weight: 600 !important;' +
        ' font-family: "Segoe UI Rounded", "SF Pro Rounded", ui-rounded,' +
        ' "Segoe UI", system-ui, sans-serif !important;' +
        ' text-shadow: 0 1px 3px rgba(0,0,0,0.45) !important; }' +
        // Kode di dalam bubble tetap mono + bobot normal (tidak ikut
        // semibold rounded lewat pewarisan dari bubble).
        '[' + BUBBLE_ATTR + '="1"] pre, [' + BUBBLE_ATTR + '="1"] code,' +
        ' [' + BUBBLE_ATTR + '="1"] kbd, [' + BUBBLE_ATTR + '="1"] samp,' +
        ' [' + BUBBLE_ATTR + '="1"] pre *, [' + BUBBLE_ATTR + '="1"] code * {' +
        ' font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace !important;' +
        ' font-weight: 400 !important; text-shadow: none !important; }';
      // Jangan tulis ulang CSS yang sama: itu memicu MutationObserver
      // dan scan tanpa henti.
      if (st.textContent !== css) st.textContent = css;
    };

    const clearOverrides = () => {
      const st = document.getElementById(STYLE_ID);
      if (st && st.parentNode) st.parentNode.removeChild(st);
      document.documentElement.classList.remove(FALLBACK_CLASS);
      document.querySelectorAll('[' + ATTR + ']').forEach((el) => el.removeAttribute(ATTR));
      document.querySelectorAll('[' + HIDE_ATTR + ']').forEach((el) => el.removeAttribute(HIDE_ATTR));
      document.querySelectorAll('[' + BUBBLE_ATTR + ']').forEach((el) => el.removeAttribute(BUBBLE_ATTR));
    };

    const isOpaqueBg = (cs) => {
      if (!cs) return false;
      if (cs.backgroundImage && cs.backgroundImage !== 'none') return true;
      const m = (cs.backgroundColor || '').match(/rgba?\(\s*[\d.]+[,\s]+[\d.]+[,\s]+[\d.]+(?:[,/\s]+([\d.]+%?))?\s*\)/i);
      if (m) {
        let a = 1;
        if (m[1] !== undefined) a = m[1].endsWith('%') ? parseFloat(m[1]) / 100 : parseFloat(m[1]);
        return a > 0.12;
      }
      return /oklch\(/.test(cs.backgroundColor || '');
    };

    const hasDirectText = (el) => {
      for (let n = el.firstChild; n; n = n.nextSibling) {
        if (n.nodeType === 3 && n.textContent && n.textContent.trim().length > 0) return true;
      }
      return false;
    };

    // Bubble pesan: kotak membulat berisi teks, lebar sebagian layar.
    // Bubble asli Muse hampir selalu mengandung tombol aksi kecil, tautan,
    // atau lampiran media, jadi keberadaan button/a TIDAK boleh menggugurkan
    // kandidat (itu sebabnya gaya Varian D tidak pernah kena di app asli:
    // bubble user tetap biru, bubble assistant tetap abu gelap). Yang tetap
    // tidak pernah ditandai: dialog, composer, pop-up opsi/menu,
    // header/nav/footer/aside, dan elemen berisi kontrol form.
    const isBubbleLike = (el, rect, cs, vw, vh) => {
      if (rect.width < 48 || rect.width > vw * 0.92) return false;
      if (rect.height < 24 || rect.height > vh * 0.8) return false;
      // Bubble yang sebagian tergeser ke bawah header tetap bubble;
      // yang gugur hanya yang seluruhnya di zona header.
      if (rect.bottom < 48) return false;
      // Bubble asli opak (biru/abu bawaan Muse). Bubble transparan hanya
      // diterima bila polos tanpa kontrol: itu kasus bubble yang hilang
      // setelah tab dibuka lagi, sedangkan kontainer transparan berisi
      // tombol biasanya item daftar/kartu, bukan bubble.
      const opaque = isOpaqueBg(cs) || el.hasAttribute(BUBBLE_ATTR);
      const radius = parseFloat(cs.borderTopLeftRadius || '0');
      if (!Number.isFinite(radius) || radius < (opaque ? 8 : 10)) return false;
      // Padding sering ada di elemen anak pembungkus teks, bukan di kotak
      // ber-radius-nya; bubble opak ber-radius tidak perlu syarat padding.
      let padOk = opaque || parseFloat(cs.paddingTop || '0') >= 4;
      if (!padOk) {
        for (let i = 0; i < el.children.length && !padOk; i += 1) {
          padOk = parseFloat(getComputedStyle(el.children[i]).paddingTop || '0') >= 4;
        }
      }
      if (!padOk) return false;
      if (el.closest('header, nav, footer, aside, form, [role="dialog"], [aria-modal="true"],' +
        ' [role="menu"], [role="listbox"], [role="navigation"], [role="banner"]')) return false;
      if (el.querySelector('input, textarea, select, [contenteditable="true"],' +
        ' [role="option"], [role="menuitem"]')) return false;
      const text = (el.innerText || el.textContent || '').trim();
      if (text.length < 2) return false;
      const buttons = el.querySelectorAll('button, [role="button"]');
      if (!opaque && buttons.length > 0) return false;
      if (buttons.length > 10) return false;
      // Pop-up opsi: banyak tombol berlabel teks yang mendominasi isi.
      // Tombol aksi bubble biasanya ikon saja, jadi tidak terhitung.
      let labelledButtons = 0;
      let buttonTextLength = 0;
      buttons.forEach((btn) => {
        const label = (btn.innerText || btn.textContent || '').trim();
        if (label.length >= 2) {
          labelledButtons += 1;
          buttonTextLength += label.length;
        }
      });
      if (labelledButtons >= 3 && buttonTextLength >= text.length * 0.5) return false;
      return true;
    };

    const scanBackdrops = () => {
      if (!cfg || !isMuseHost() || !document.body) return;
      ensureStyle();
      const vw = window.innerWidth || 1000;
      const vh = window.innerHeight || 700;

      // 1) Kumpulkan bubble dulu (yang paling luar menang, supaya lampiran
      // media/kartu kecil di dalam bubble tidak merebut tanda dari bubble
      // induknya), supaya scan backdrop tidak pernah menelanjangi elemen
      // berisi teks pesan.
      const bubbleCandidates = [];
      const bubbleEls = document.querySelectorAll('div, section, article, li');
      for (let i = 0; i < bubbleEls.length; i += 1) {
        const el = bubbleEls[i];
        if (!el || el.nodeType !== 1 || !el.getBoundingClientRect) continue;
        const rect = el.getBoundingClientRect();
        if (!rect || rect.width <= 0 || rect.height <= 0) continue;
        const cs = getComputedStyle(el);
        if (cs && isBubbleLike(el, rect, cs, vw, vh)) {
          bubbleCandidates.push({ el, area: rect.width * rect.height });
        }
      }
      bubbleCandidates.sort((a, b) => b.area - a.area);
      const bubbleSet = new Set();
      for (const cand of bubbleCandidates) {
        let insideChosenBubble = false;
        bubbleSet.forEach((chosen) => {
          if (chosen.contains(cand.el)) insideChosenBubble = true;
        });
        if (!insideChosenBubble) bubbleSet.add(cand.el);
      }

      // 2) Backdrop fullscreen/edge-band opak -> transparan, wallpaper
      // bawaan Muse -> disembunyikan. Elemen berisi banyak teks pesan
      // (selain kontainer fullscreen utama) tidak disentuh.
      const backdropSet = new Set();
      const hideSet = new Set();
      const candidates = document.querySelectorAll('div, header, footer, nav, section, aside, main, canvas, img, video');
      for (let i = 0; i < candidates.length; i += 1) {
        const el = candidates[i];
        if (!el || el.nodeType !== 1) continue;
        if (bubbleSet.has(el)) continue;
        if (el.closest('[role="dialog"], [aria-modal="true"]')) continue;
        const rect = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
        if (!rect || rect.width <= 0 || rect.height <= 0) continue;
        const isFullScreen = rect.width >= vw * 0.85 && rect.height >= vh * 0.85;
        const isEdgeBand = rect.width >= vw * 0.72 && rect.height < vh * 0.85 &&
          (rect.top <= 48 || rect.bottom >= vh - 48);
        if (!isFullScreen && !isEdgeBand) continue;
        const tag = el.tagName;
        const cs = getComputedStyle(el);
        if (!cs) continue;
        if (tag === 'CANVAS' || tag === 'IMG' || tag === 'VIDEO') {
          // Wallpaper bawaan Muse: media fullscreen non-interaktif.
          const z = parseInt(cs.zIndex || '0', 10);
          if (isFullScreen && (cs.pointerEvents === 'none' || !Number.isFinite(z) || z <= 1)) {
            hideSet.add(el);
          }
          continue;
        }
        if (hasDirectText(el)) continue;
        if (isEdgeBand && !isFullScreen &&
            (el.innerText || '').trim().length > 120) continue;
        // Elemen yang sudah ditandai tampak transparan karena tanda itu
        // sendiri; tanpa pengecualian ini scan berikutnya mencabutnya dan
        // backdrop berkedip opak/transparan bergantian.
        if (isOpaqueBg(cs) || el.hasAttribute(ATTR)) backdropSet.add(el);
      }

      // 3) Terapkan hasil scan dan cabut tanda basi. Node DOM yang didaur
      // ulang SPA (mis. setelah tab ditutup/dibuka lagi) tidak boleh
      // mewarisi tanda transparan/sembunyi dari peran lamanya.
      const applySet = (attr, set) => {
        document.querySelectorAll('[' + attr + ']').forEach((el) => {
          if (!set.has(el)) el.removeAttribute(attr);
        });
        set.forEach((el) => el.setAttribute(attr, '1'));
      };
      applySet(BUBBLE_ATTR, bubbleSet);
      applySet(ATTR, backdropSet);
      applySet(HIDE_ATTR, hideSet);
    };

    const scheduleScan = () => {
      if (!cfg || scanTimer !== null) return;
      // Timer polos, bukan requestAnimationFrame: rAF bisa tidak pernah
      // jalan di WebView yang tab-nya baru dibuka ulang/background,
      // dan scan yang macet berarti tanda basi tidak pernah dicabut.
      scanTimer = setTimeout(() => {
        scanTimer = null;
        scanBackdrops();
      }, 120);
    };

    window.__maamApplyChatTheme = (next) => {
      cfg = next || null;
      if (!isMuseHost()) return;
      if (!cfg) {
        if (scanTimer !== null) { clearTimeout(scanTimer); scanTimer = null; }
        if (observer) { observer.disconnect(); observer = null; }
        clearOverrides();
        return;
      }
      document.documentElement.classList.remove(FALLBACK_CLASS);
      if (cfg.image) {
        // Kalau CSP memblokir gambar data:, jatuh ke gradien warna tema.
        const probe = new Image();
        probe.onerror = () => {
          document.documentElement.classList.add(FALLBACK_CLASS);
          ensureStyle();
        };
        probe.src = cfg.image;
      }
      ensureStyle();
      scanBackdrops();
      if (!observer && document.documentElement) {
        observer = new MutationObserver(scheduleScan);
        observer.observe(document.documentElement, {
          childList: true, subtree: true, attributes: true,
          attributeFilter: ['class', 'style'],
        });
      }
    };
  }

  const apply = () => {
    if (window.__maamApplyChatTheme) window.__maamApplyChatTheme(__MAAM_CHAT_THEME_CFG__);
  };
  if (document.readyState === 'loading') {
    document.addEventListener('DOMContentLoaded', apply, { once: true });
  }
  apply();
  window.addEventListener('load', apply);
})();
"#;

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn wallpaper_mode_builds_data_uri_js() {
    let js = build_chat_theme_js("wallpaper:hiu-samudra", true);
    assert!(js.contains("__maamApplyChatTheme"));
    assert!(js.contains("data:image/jpeg;base64,"));
    assert!(js.contains("hiu-samudra"));
    // Bubble pesan harus dipaksa kaca bertema (regresi tab dibuka lagi).
    assert!(js.contains("data-maam-chat-bubble"));
    assert!(js.contains("backdrop-filter"));
  }

  #[test]
  fn disabled_or_plain_modes_clear() {
    assert!(build_chat_theme_js("wallpaper:hiu-samudra", false).contains("null"));
    assert!(build_chat_theme_js("dark", true).contains("null"));
    assert!(build_chat_theme_js("wallpaper:tidak-ada", true).contains("null"));
  }

  #[test]
  fn svg_payload_extraction_is_lossless_shape() {
    let svg = r#"<svg><image href="data:image/jpeg;base64,/9j/2Q=="/></svg>"#;
    assert_eq!(
      extract_jpeg_data_uri(svg).as_deref(),
      Some("data:image/jpeg;base64,/9j/2Q==")
    );
    assert_eq!(extract_jpeg_data_uri("<svg/>"), None);
    assert_eq!(extract_jpeg_data_uri("data:image/jpeg;base64,!!"), None);
    // Setiap tema wallpaper harus menghasilkan payload dari SVG-nya.
    for def in DEFS.iter().filter(|d| d.id != "cosmic") {
      let uri = def.image_svg.and_then(extract_jpeg_data_uri);
      assert!(uri.is_some(), "tema {} tanpa payload", def.id);
    }
  }

  #[test]
  fn cosmic_is_gradient_without_image() {
    let js = build_chat_theme_js("cosmic", true);
    assert!(js.contains("\"cosmic\""));
    assert!(!js.contains("data:image/jpeg"));
  }
}
