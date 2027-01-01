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
  const PSEUDO_ATTR = 'data-maam-chat-bubble-pseudo';
  const SIDEBAR_ATTR = 'data-maam-chat-sidebar';
  const SIDEBAR_ACTIVE_ATTR = 'data-maam-chat-sidebar-active';
  const FALLBACK_CLASS = '__maam-chat-theme-fallback';
  // Atribut diulang untuk menaikkan spesifisitas: CSS Muse yang memakai
  // !important dengan beberapa class tidak boleh mengalahkan gaya bubble.
  const BSEL = ('[' + BUBBLE_ATTR + '="1"]').repeat(4);

  if (!window.__maamChatThemeInstalled) {
    window.__maamChatThemeInstalled = true;
    let cfg = null;
    let observers = new Map();
    let scanTimer = null;
    let safetyTimer = null;
    // Gaya inline asli bubble yang ditimpa, untuk dipulihkan saat tema mati.
    const savedInline = new WeakMap();
    const INLINE_PROPS = ['background', 'background-image', 'color', 'font-weight',
      'font-family', 'text-shadow', '-webkit-backdrop-filter', 'backdrop-filter', 'box-shadow'];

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

    const bubbleFont = '"Segoe UI Rounded", "SF Pro Rounded", ui-rounded,' +
      ' "Segoe UI", system-ui, sans-serif';

    // Drawer/sidebar daftar chat: panel kaca tembus wallpaper tema yang
    // sama, bukan abu-abu solid. Tint panel tema + blur menjaga teks/ikon
    // tetap terbaca di atas wallpaper; kontainer opak di dalamnya dibuat
    // transparan supaya kacanya tidak tertutup lapisan abu-abu kedua.
    const sidebarCss = () => {
      const S = ('[' + SIDEBAR_ATTR + '="1"]').repeat(3);
      const accentGlass = /^#[0-9a-f]{6}$/i.test(cfg.accent || '')
        ? cfg.accent + '66' : bubbleBgCss();
      return S + ' { background: rgba(' + cfg.panel + ', 0.52) !important;' +
        ' background-image: none !important;' +
        ' -webkit-backdrop-filter: blur(18px) saturate(1.3) !important;' +
        ' backdrop-filter: blur(18px) saturate(1.3) !important;' +
        ' border-right: 1px solid rgba(255,255,255,0.14) !important;' +
        ' box-shadow: 8px 0 32px rgba(0,0,0,0.25) !important;' +
        ' color: #f8fafc !important; }' +
        S + ' div, ' + S + ' section, ' + S + ' nav, ' + S + ' aside,' +
        ' ' + S + ' header, ' + S + ' footer, ' + S + ' ul, ' + S + ' li,' +
        ' ' + S + ' button { background-color: transparent !important;' +
        ' background-image: none !important; box-shadow: none !important; }' +
        S + ', ' + S + ' *:not(input, textarea) { color: #f8fafc !important;' +
        ' text-shadow: 0 1px 3px rgba(0,0,0,0.5) !important; }' +
        S + ' svg { color: inherit !important; }' +
        S + ' input, ' + S + ' textarea {' +
        ' background: rgba(255,255,255,0.10) !important;' +
        ' color: #fff !important;' +
        ' border-color: rgba(255,255,255,0.22) !important; }' +
        // Item aktif tetap kelihatan: kaca aksen tema di atas panel.
        S + ' [' + SIDEBAR_ACTIVE_ATTR + '="1"],' +
        ' ' + S + ' [aria-current="true"], ' + S + ' [aria-current="page"],' +
        ' ' + S + ' [aria-selected="true"] {' +
        ' background: ' + accentGlass + ' !important;' +
        ' background-image: none !important; color: #fff !important;' +
        ' box-shadow: inset 0 0 0 1px rgba(255,255,255,0.18) !important; }';
    };

    const themeCss = (isTopDocument) => {
      const bg = wallpaperCss();
      let css = '';
      if (isTopDocument) {
        css +=
          'html { background-color: rgb(' + cfg.panel + ') !important; }' +
          'html, body { background-image: ' + bg + ' !important;' +
          ' background-size: cover !important; background-repeat: no-repeat !important;' +
          ' background-position: ' + cfg.position + ' !important;' +
          ' background-attachment: fixed !important; }' +
          '@media (max-width: 640px) { html, body { background-position: ' + cfg.positionMobile + ' !important; } }';
      }
      css +=
        '[' + ATTR + '="1"] { background: transparent !important;' +
        ' background-color: transparent !important; background-image: none !important;' +
        ' box-shadow: none !important; }' +
        '[' + HIDE_ATTR + '="1"] { opacity: 0 !important; }' +
        // Bubble pesan Varian D (pilihan Fai, semua tema): kaca jenuh
        // mengikuti aksen tema + teks putih semibold rounded. Setelah tab
        // ditutup/dibuka lagi Muse kadang merender bubble transparan di
        // atas wallpaper sinkron, jadi background-nya dipaksa di sini.
        BSEL + ' { background: ' + bubbleBgCss() + ' !important;' +
        ' background-image: none !important;' +
        ' -webkit-backdrop-filter: blur(14px) saturate(1.35) !important;' +
        ' backdrop-filter: blur(14px) saturate(1.35) !important;' +
        ' box-shadow: inset 0 0 0 1px rgba(255,255,255,0.14), 0 4px 24px rgba(0,0,0,0.28) !important; }' +
        // Background bubble yang digambar pseudo-element: matikan, warna
        // tema dipasang di elemennya sendiri.
        '[' + PSEUDO_ATTR + '="1"]::before, [' + PSEUDO_ATTR + '="1"]::after {' +
        ' background: transparent !important; background-image: none !important;' +
        ' box-shadow: none !important; }' +
        sidebarCss() +
        BSEL + ',' +
        ' ' + BSEL + ' *:not(pre, pre *, code, code *, kbd, kbd *, samp, samp *) {' +
        ' color: #fff !important; font-weight: 600 !important;' +
        ' font-family: ' + bubbleFont + ' !important;' +
        ' text-shadow: 0 1px 3px rgba(0,0,0,0.45) !important; }' +
        // Kode di dalam bubble tetap mono + bobot normal (tidak ikut
        // semibold rounded lewat pewarisan dari bubble).
        BSEL + BSEL + ' pre, ' + BSEL + BSEL + ' code,' +
        ' ' + BSEL + BSEL + ' kbd, ' + BSEL + BSEL + ' samp,' +
        ' ' + BSEL + BSEL + ' pre *, ' + BSEL + BSEL + ' code * {' +
        ' font-family: ui-monospace, SFMono-Regular, Menlo, Consolas, monospace !important;' +
        ' font-weight: 400 !important; text-shadow: none !important; }';
      return css;
    };

    // Root yang dipindai: dokumen utama, shadow root terbuka, dan dokumen
    // iframe same-origin. Bubble Muse bisa hidup di salah satu dari itu;
    // querySelectorAll dokumen utama tidak menembus shadow/iframe, dan itu
    // membuat bubble tidak pernah terdeteksi walau background tersinkron.
    const collectRoots = () => {
      const roots = [{ node: document, doc: document, top: true }];
      const seen = new Set([document]);
      const walk = (rootNode, doc) => {
        let els;
        try { els = rootNode.querySelectorAll('*'); } catch (e) { return; }
        els.forEach((el) => {
          try {
            if (el.shadowRoot && !seen.has(el.shadowRoot)) {
              seen.add(el.shadowRoot);
              roots.push({ node: el.shadowRoot, doc, top: false });
              walk(el.shadowRoot, doc);
            }
            if (el.tagName === 'IFRAME') {
              if (!el.__maamLoadHooked) {
                el.__maamLoadHooked = true;
                el.addEventListener('load', () => scheduleScan());
              }
              const frameDoc = el.contentDocument;
              if (frameDoc && frameDoc.documentElement) {
                if (!seen.has(frameDoc)) {
                  seen.add(frameDoc);
                  roots.push({ node: frameDoc, doc: frameDoc, top: false });
                  walk(frameDoc, frameDoc);
                }
              }
              // contentDocument null = cross-origin (atau belum termuat):
              // bubble di dalamnya tidak terjangkau injeksi sama sekali.
            }
          } catch (e) { /* root aneh: lewati */ }
        });
      };
      walk(document, document);
      return roots;
    };

    const ensureStyleIn = (root) => {
      if (!cfg) return;
      const doc = root.doc;
      let st = null;
      try { st = root.node.getElementById ? root.node.getElementById(STYLE_ID) : null; } catch (e) { st = null; }
      if (!st && root.node.querySelector) {
        try { st = root.node.querySelector('#' + STYLE_ID); } catch (e) { st = null; }
      }
      if (!st) {
        st = doc.createElement('style');
        st.id = STYLE_ID;
        const parent = root.top
          ? (doc.head || doc.documentElement)
          : (root.node.head || root.node.documentElement || root.node);
        if (parent) parent.appendChild(st);
      }
      const css = themeCss(root.top);
      // Jangan tulis ulang CSS yang sama: itu memicu MutationObserver
      // dan scan tanpa henti.
      if (st.textContent !== css) st.textContent = css;
    };

    const ensureStyle = () => {
      if (!cfg) return;
      collectRoots().forEach((root) => {
        try { ensureStyleIn(root); } catch (e) { /* root aneh: lanjut */ }
      });
    };

    const restoreInline = (el) => {
      const saved = savedInline.get(el);
      if (!saved) return;
      INLINE_PROPS.forEach((prop) => {
        const prev = saved[prop];
        if (prev && prev.value) el.style.setProperty(prop, prev.value, prev.priority);
        else el.style.removeProperty(prop);
      });
      savedInline.delete(el);
      delete el.__maamInlineBg;
    };

    // Gaya inline !important mengalahkan stylesheet !important Muse
    // (termasuk inline style Muse sendiri), jadi bubble yang sudah
    // terdeteksi pasti berubah warna, bukan kalah spesifisitas.
    const applyInlineBubble = (el) => {
      // Jangan tulis ulang gaya yang sama: mutasi atribut style memicu
      // observer dan scan berputar tanpa henti.
      if (el.__maamInlineBg === bubbleBgCss()) return;
      el.__maamInlineBg = bubbleBgCss();
      if (!savedInline.has(el)) {
        const saved = {};
        INLINE_PROPS.forEach((prop) => {
          saved[prop] = {
            value: el.style.getPropertyValue(prop),
            priority: el.style.getPropertyPriority(prop),
          };
        });
        savedInline.set(el, saved);
      }
      el.style.setProperty('background', bubbleBgCss(), 'important');
      el.style.setProperty('background-image', 'none', 'important');
      el.style.setProperty('color', '#fff', 'important');
      el.style.setProperty('font-weight', '600', 'important');
      el.style.setProperty('font-family', bubbleFont, 'important');
      el.style.setProperty('text-shadow', '0 1px 3px rgba(0,0,0,0.45)', 'important');
      el.style.setProperty('-webkit-backdrop-filter', 'blur(14px) saturate(1.35)', 'important');
      el.style.setProperty('backdrop-filter', 'blur(14px) saturate(1.35)', 'important');
      el.style.setProperty('box-shadow',
        'inset 0 0 0 1px rgba(255,255,255,0.14), 0 4px 24px rgba(0,0,0,0.28)', 'important');
    };

    const clearOverrides = () => {
      collectRoots().forEach((root) => {
        try {
          const st = root.node.querySelector ? root.node.querySelector('#' + STYLE_ID) : null;
          if (st && st.parentNode) st.parentNode.removeChild(st);
          [ATTR, HIDE_ATTR, BUBBLE_ATTR, PSEUDO_ATTR,
            SIDEBAR_ATTR, SIDEBAR_ACTIVE_ATTR].forEach((attr) => {
            root.node.querySelectorAll('[' + attr + ']').forEach((el) => {
              if (attr === BUBBLE_ATTR) restoreInline(el);
              el.removeAttribute(attr);
            });
          });
          // Installer di dalam iframe same-origin harus ikut mati, kalau
          // tidak observer-nya memasang tanda lagi setelah dibersihkan.
          if (!root.top && root.doc.defaultView &&
              root.doc.defaultView !== window &&
              root.doc.defaultView.__maamApplyChatTheme) {
            root.doc.defaultView.__maamApplyChatTheme(null);
          }
        } catch (e) { /* lanjut ke root berikutnya */ }
      });
      document.documentElement.classList.remove(FALLBACK_CLASS);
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
      return /(oklch|oklab|lab|lch|color)\(/.test(cs.backgroundColor || '');
    };

    const hasDirectText = (el) => {
      for (let n = el.firstChild; n; n = n.nextSibling) {
        if (n.nodeType === 3 && n.textContent && n.textContent.trim().length > 0) return true;
      }
      return false;
    };

    const maxRadius = (cs) => Math.max(
      parseFloat(cs.borderTopLeftRadius || '0') || 0,
      parseFloat(cs.borderTopRightRadius || '0') || 0,
      parseFloat(cs.borderBottomLeftRadius || '0') || 0,
      parseFloat(cs.borderBottomRightRadius || '0') || 0);

    // Zona eksklusi (header/nav/aside/form) hanya berlaku bila ancestor-nya
    // memang chrome aplikasi: bar sempit di tepi atau sidebar ramping.
    // Kalau seluruh area chat dibungkus <aside>/<nav>/<form> sebesar layar,
    // ancestor itu adalah konten utama yang salah label, bukan chrome, dan
    // mengecualikannya membuat semua bubble lolos dari deteksi.
    const inExcludedZone = (el, vw, vh) => {
      if (el.closest('[role="dialog"], [aria-modal="true"], [role="menu"],' +
        ' [role="listbox"], [role="menuitem"], [role="option"]')) return true;
      const zone = el.closest('header, nav, footer, aside, form,' +
        ' [role="navigation"], [role="banner"], [role="contentinfo"]');
      if (!zone) return false;
      const r = zone.getBoundingClientRect();
      const chromeSized = r.width <= vw * 0.42 || r.height <= vh * 0.28;
      return chromeSized;
    };

    const parentOfEl = (el) => (el && (el.parentElement ||
      (el.getRootNode && el.getRootNode().host))) || null;
    const interactiveCount = (el) => {
      try {
        return el.querySelectorAll('button, a, input, select, textarea,' +
          ' [role="button"], [role="tab"], [role="link"], [tabindex]').length;
      } catch (e) { return 0; }
    };
    // Panel chrome tegak di tepi kiri/kanan (drawer daftar chat Muse):
    // tinggi hampir selayar, ramping di layout biasa, atau overlay
    // fixed/absolute yang lebih lebar di HP. Kontainer chat utama tidak
    // memenuhi bentuk ini (lebar, atau tidak menempel tepi), dan baris
    // pesan virtual-list yang absolute selebar kontainer juga tidak.
    const isEdgePanel = (el, rect, cs, vw, vh) => {
      if (!rect || rect.height < vh * 0.55 || rect.width < 150) return false;
      if (rect.top > vh * 0.25) return false;
      const atLeft = rect.left <= vw * 0.12;
      const atRight = rect.right >= vw * 0.88;
      if (!atLeft && !atRight) return false;
      const overlay = cs && (cs.position === 'fixed' || cs.position === 'absolute');
      if (rect.width > vw * 0.48 && !(overlay && rect.width <= vw * 0.88 &&
          rect.height >= vh * 0.8)) return false;
      return interactiveCount(el) >= 3 ||
        !!el.querySelector('input[type="search"], input[placeholder]') ||
        /^(NAV|ASIDE|HEADER)$/.test(el.tagName) ||
        el.getAttribute('role') === 'navigation';
    };
    // Drawer sidebar kiri yang dijadikan panel kaca: panel tepi kiri
    // opak terbesar. Pembungkus transparan di sekelilingnya tidak
    // dipilih; lapisan opak terdalam yang seukuran dipilih yang terluar
    // supaya seluruh drawer ikut kaca.
    const findSidebarPanel = (els, vw, vh, gcs) => {
      const found = [];
      for (let i = 0; i < els.length; i += 1) {
        const el = els[i];
        try {
          if (!el || el.nodeType !== 1) continue;
          const rect = el.getBoundingClientRect();
          if (!rect || rect.left > vw * 0.12) continue;
          const cs = gcs(el);
          if (!cs || cs.display === 'none' || cs.visibility === 'hidden') continue;
          if (!isEdgePanel(el, rect, cs, vw, vh)) continue;
          if (!isOpaqueBg(cs) && !el.hasAttribute(SIDEBAR_ATTR)) continue;
          let depth = 0;
          for (let n = el; n; n = parentOfEl(n)) depth += 1;
          found.push({ el, area: rect.width * rect.height, depth });
        } catch (e) { /* lewati */ }
      }
      if (!found.length) return null;
      const maxArea = Math.max(...found.map((f) => f.area));
      found.sort((a, b) => (b.area - a.area) || (a.depth - b.depth));
      const near = found.filter((f) => f.area >= maxArea * 0.9);
      near.sort((a, b) => a.depth - b.depth);
      return near[0].el;
    };

    // Bubble pesan: kotak membulat berisi teks, lebar sebagian layar.
    // Bubble asli Muse hampir selalu mengandung tombol aksi kecil, tautan,
    // atau lampiran media, jadi keberadaan button/a TIDAK boleh menggugurkan
    // kandidat. Yang tetap tidak pernah ditandai: dialog, composer,
    // pop-up opsi/menu, chrome header/nav/sidebar, dan elemen berisi
    // kontrol form.
    // Mengembalikan { ok, reason, opaque, radius, pseudoBg }.
    const isBubbleLike = (el, rect, cs, vw, vh, gcs) => {
      let opaque = isOpaqueBg(cs) || el.hasAttribute(BUBBLE_ATTR);
      let radius = maxRadius(cs);
      let pseudoBg = false;
      if ((!opaque || radius < 6) && rect.width >= 24 && rect.height >= 16) {
        for (const pseudo of ['::before', '::after']) {
          const pcs = gcs(el, pseudo);
          if (pcs && isOpaqueBg(pcs)) {
            pseudoBg = true;
            opaque = true;
            radius = Math.max(radius, maxRadius(pcs));
            break;
          }
        }
      }
      const verdict = (ok, reason) => ({ ok, reason, opaque, radius, pseudoBg });
      if (rect.width < 48 || rect.width > vw * 0.97) return verdict(false, 'lebar');
      if (rect.height < 24 || rect.height > vh * 2) return verdict(false, 'tinggi');
      // Bubble yang sebagian tergeser ke bawah header tetap bubble;
      // yang gugur hanya yang seluruhnya di zona header.
      if (rect.bottom < 48) return verdict(false, 'zona-header');
      if (!Number.isFinite(radius) || radius < (opaque ? 6 : 10)) return verdict(false, 'radius');
      // Padding sering ada di elemen anak pembungkus teks, bukan di kotak
      // ber-radius-nya; bubble opak ber-radius tidak perlu syarat padding.
      let padOk = opaque || parseFloat(cs.paddingTop || '0') >= 4;
      if (!padOk) {
        for (let i = 0; i < el.children.length && !padOk; i += 1) {
          padOk = parseFloat(gcs(el.children[i]).paddingTop || '0') >= 4;
        }
      }
      if (!padOk) return verdict(false, 'padding');
      if (inExcludedZone(el, vw, vh)) return verdict(false, 'zona-eksklusi');
      if (el.querySelector('input, textarea, select, [contenteditable="true"],' +
        ' [role="option"], [role="menuitem"]')) return verdict(false, 'kontrol-form');
      const text = (el.textContent || '').trim();
      if (text.length < 2) return verdict(false, 'teks');
      const buttons = el.querySelectorAll('button, [role="button"]');
      // Bubble transparan hanya diterima bila polos tanpa kontrol: itu
      // kasus bubble yang hilang setelah tab dibuka lagi, sedangkan
      // kontainer transparan berisi tombol biasanya item daftar/kartu.
      if (!opaque && buttons.length > 0) return verdict(false, 'transparan-tombol');
      if (buttons.length > 24) return verdict(false, 'tombol-banyak');
      // Pop-up opsi: tombol berlabel teks yang bertumpuk selebar elemen.
      // Chip saran di dalam bubble biasanya sebaris dan sempit, tombol
      // aksi bubble biasanya ikon saja; keduanya tidak menggugurkan.
      let stackedLabelled = 0;
      buttons.forEach((btn) => {
        const label = (btn.textContent || '').trim();
        if (label.length < 2) return;
        const br = btn.getBoundingClientRect();
        if (br.width >= rect.width * 0.7) stackedLabelled += 1;
      });
      if (stackedLabelled >= 3) return verdict(false, 'popup-opsi');
      el.__maamPseudoBg = pseudoBg;
      return verdict(true, null);
    };

    // Elemen yang tidak pernah jadi bubble itu sendiri (chip/tombol/link/
    // media/form), walau bentuknya membulat dan opak.
    const NON_BUBBLE_TAGS = new Set(['BUTTON', 'A', 'INPUT', 'SELECT', 'TEXTAREA',
      'LABEL', 'SUMMARY', 'IMG', 'VIDEO', 'CANVAS', 'SVG', 'PATH', 'IFRAME',
      'SCRIPT', 'STYLE', 'LINK', 'META', 'HEAD', 'HTML', 'BODY', 'BR', 'HR',
      'OPTION', 'PROGRESS', 'METER', 'AUDIO', 'SOURCE', 'TRACK', 'MAP', 'AREA']);

    const scanRoot = (root) => {
      const view = root.doc.defaultView || window;
      const vw = view.innerWidth || window.innerWidth || 1000;
      const vh = view.innerHeight || window.innerHeight || 700;
      // getComputedStyle harus milik view pemilik elemen (iframe).
      const gcs = view.getComputedStyle.bind(view);
      ensureStyleIn(root);
      // Drawer sidebar kiri: dijadikan panel kaca (bukan bubble), dan
      // isinya dikeluarkan dari deteksi bubble/backdrop.
      const allEls = root.node.querySelectorAll('*');
      const sidebarPanel = findSidebarPanel(allEls, vw, vh, gcs);

      // 1) Kumpulkan bubble dulu (yang paling luar menang, supaya lampiran
      // media/kartu kecil di dalam bubble tidak merebut tanda dari bubble
      // induknya), supaya scan backdrop tidak pernah menelanjangi elemen
      // berisi teks pesan. Semua elemen dipindai, bukan hanya div: bubble
      // bisa berupa span/p/custom element. Satu elemen aneh yang melempar
      // error tidak boleh membatalkan seluruh scan.
      const bubbleCandidates = [];
      const bubbleEls = allEls;
      for (let i = 0; i < bubbleEls.length; i += 1) {
        const el = bubbleEls[i];
        try {
          if (!el || el.nodeType !== 1) continue;
          if (sidebarPanel && (el === sidebarPanel || sidebarPanel.contains(el))) continue;
          if (NON_BUBBLE_TAGS.has(el.tagName)) continue;
          const role = el.getAttribute && el.getAttribute('role');
          if (role === 'button' || role === 'link' || role === 'tab' ||
              role === 'menuitem' || role === 'option') continue;
          const rect = el.getBoundingClientRect();
          if (!rect || rect.width <= 0 || rect.height <= 0) continue;
          const cs = gcs(el);
          if (!cs || cs.display === 'none' || cs.visibility === 'hidden') continue;
          const verdict = isBubbleLike(el, rect, cs, vw, vh, gcs);
          if (verdict.ok) {
            bubbleCandidates.push({ el, area: rect.width * rect.height,
              opaque: verdict.opaque, radius: verdict.radius });
          }
        } catch (e) { /* elemen aneh: lewati */ }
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

      // Terapkan tanda bubble segera, sebelum scan backdrop: kegagalan di
      // fase backdrop tidak boleh membatalkan penandaan bubble.
      root.node.querySelectorAll('[' + BUBBLE_ATTR + ']').forEach((el) => {
        if (!bubbleSet.has(el)) {
          restoreInline(el);
          el.removeAttribute(BUBBLE_ATTR);
          el.removeAttribute(PSEUDO_ATTR);
        }
      });
      bubbleSet.forEach((el) => {
        el.setAttribute(BUBBLE_ATTR, '1');
        if (el.__maamPseudoBg) el.setAttribute(PSEUDO_ATTR, '1');
        else el.removeAttribute(PSEUDO_ATTR);
        applyInlineBubble(el);
      });

      // 2) Backdrop fullscreen/edge-band opak -> transparan, wallpaper
      // bawaan Muse -> disembunyikan. Elemen berisi banyak teks pesan
      // (selain kontainer fullscreen utama) tidak disentuh.
      const backdropSet = new Set();
      const hideSet = new Set();
      const candidates = root.node.querySelectorAll('div, header, footer, nav, section, aside, main, canvas, img, video');
      for (let i = 0; i < candidates.length; i += 1) {
        const el = candidates[i];
        try {
          if (!el || el.nodeType !== 1) continue;
          if (bubbleSet.has(el)) continue;
          if (sidebarPanel && (el === sidebarPanel || sidebarPanel.contains(el))) continue;
          if (el.closest('[role="dialog"], [aria-modal="true"]')) continue;
          const rect = el.getBoundingClientRect ? el.getBoundingClientRect() : null;
          if (!rect || rect.width <= 0 || rect.height <= 0) continue;
          const isFullScreen = rect.width >= vw * 0.85 && rect.height >= vh * 0.85;
          const isEdgeBand = rect.width >= vw * 0.72 && rect.height < vh * 0.85 &&
            (rect.top <= 48 || rect.bottom >= vh - 48);
          if (!isFullScreen && !isEdgeBand) continue;
          const tag = el.tagName;
          const cs = gcs(el);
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
        } catch (e) { /* lewati elemen ini */ }
      }

      // 3) Cabut tanda backdrop/sembunyi basi. Node DOM yang didaur ulang
      // SPA (mis. setelah tab ditutup/dibuka lagi) tidak boleh mewarisi
      // tanda transparan/sembunyi dari peran lamanya.
      const applySet = (attr, set) => {
        root.node.querySelectorAll('[' + attr + ']').forEach((el) => {
          if (!set.has(el)) el.removeAttribute(attr);
        });
        set.forEach((el) => el.setAttribute(attr, '1'));
      };
      applySet(ATTR, backdropSet);
      applySet(HIDE_ATTR, hideSet);

      // 4) Panel kaca sidebar + item aktifnya. Item aktif: penanda
      // aria/data bila ada, selain itu baris opak membulat selebar
      // panel (pill "Main chat" di screenshot Fai).
      const sidebarSet = new Set();
      const sidebarActiveSet = new Set();
      if (sidebarPanel && !bubbleSet.has(sidebarPanel)) {
        sidebarSet.add(sidebarPanel);
        const panelRect = sidebarPanel.getBoundingClientRect();
        const descendants = sidebarPanel.querySelectorAll('*');
        for (let i = 0; i < descendants.length; i += 1) {
          const el = descendants[i];
          try {
            if (bubbleSet.has(el)) continue;
            const rect = el.getBoundingClientRect();
            if (!rect || rect.width < panelRect.width * 0.55 ||
                rect.height < 26 || rect.height > 76) continue;
            const text = (el.textContent || '').trim();
            if (text.length < 2 || text.length > 90) continue;
            const marked = el.getAttribute('aria-current') === 'true' ||
              el.getAttribute('aria-current') === 'page' ||
              el.getAttribute('aria-selected') === 'true' ||
              el.getAttribute('data-active') === 'true';
            const cs = gcs(el);
            const pill = cs && isOpaqueBg(cs) &&
              !el.hasAttribute(SIDEBAR_ACTIVE_ATTR) && maxRadius(cs) >= 6;
            const pillMarked = el.hasAttribute(SIDEBAR_ACTIVE_ATTR) &&
              maxRadius(cs) >= 6;
            if (marked || pill || pillMarked) sidebarActiveSet.add(el);
          } catch (e) { /* lewati */ }
        }
        // Baris aktif bersarang (pill di dalam baris): yang terdalam saja.
        [...sidebarActiveSet].forEach((el) => {
          [...sidebarActiveSet].forEach((other) => {
            if (other !== el && el.contains(other)) sidebarActiveSet.delete(el);
          });
        });
      }
      applySet(SIDEBAR_ATTR, sidebarSet);
      applySet(SIDEBAR_ACTIVE_ATTR, sidebarActiveSet);
    };

    const scanBackdrops = () => {
      if (!cfg || !isMuseHost() || !document.body) return;
      const roots = collectRoots();
      // Observer untuk root yang baru muncul (shadow/iframe), dan cabut
      // observer root yang sudah hilang dari dokumen.
      const liveNodes = new Set(roots.map((r) => r.node));
      observers.forEach((obs, node) => {
        if (!liveNodes.has(node)) { obs.disconnect(); observers.delete(node); }
      });
      roots.forEach((root) => {
        // Iframe same-origin yang punya installer sendiri: delegasikan
        // konfigurasi terbaru ke sana (eval live-update hanya mencapai
        // frame utama), jangan pindai dari sini supaya tidak berebut.
        const frameView = !root.top && root.doc.defaultView;
        if (frameView && frameView !== window && frameView.__maamApplyChatTheme) {
          try { frameView.__maamApplyChatTheme(cfg); } catch (e) { /* abaikan */ }
          return;
        }
        try { scanRoot(root); } catch (e) { /* root lain tetap dipindai */ }
        const observeTarget = root.top ? document.documentElement : root.node;
        if (observeTarget && !observers.has(root.node)) {
          try {
            const obs = new MutationObserver(() => scheduleScan());
            obs.observe(observeTarget, {
              childList: true, subtree: true, attributes: true,
              attributeFilter: ['class', 'style', 'hidden'],
            });
            observers.set(root.node, obs);
          } catch (e) { /* root tidak bisa diobserve: safety timer menutup */ }
        }
      });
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

    const onScrollOrResize = () => scheduleScan();

    window.__maamApplyChatTheme = (next) => {
      cfg = next || null;
      if (!isMuseHost()) return;
      if (!cfg) {
        if (scanTimer !== null) { clearTimeout(scanTimer); scanTimer = null; }
        if (safetyTimer !== null) { clearInterval(safetyTimer); safetyTimer = null; }
        observers.forEach((obs) => obs.disconnect());
        observers.clear();
        window.removeEventListener('scroll', onScrollOrResize, true);
        window.removeEventListener('resize', onScrollOrResize);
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
      // Jaring pengaman: daftar virtual yang mendaur ulang node saat
      // scroll, shadow root/iframe yang muncul belakangan, dan perubahan
      // gaya lewat CSSOM tidak selalu memicu MutationObserver.
      window.addEventListener('scroll', onScrollOrResize, true);
      window.addEventListener('resize', onScrollOrResize);
      if (safetyTimer === null) {
        safetyTimer = setInterval(() => {
          if (cfg && document.visibilityState !== 'hidden') scanBackdrops();
        }, 2500);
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
})();"#;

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
    // Bubble bisa hidup di shadow root/iframe dan kalah spesifisitas:
    // pemindaian harus menembus root itu dan gaya inline harus dipasang.
    assert!(js.contains("shadowRoot"));
    assert!(js.contains("contentDocument"));
    assert!(js.contains("__maamInlineBg"));
    // Sidebar daftar chat jadi panel kaca wallpaper.
    assert!(js.contains("data-maam-chat-sidebar"));
    assert!(js.contains("data-maam-chat-sidebar-active"));
    // Kotak hijau diagnostik sudah dicabut total.
    assert!(!js.contains("__maam_diag"));
    assert!(!js.contains("MAAM-diag"));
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
