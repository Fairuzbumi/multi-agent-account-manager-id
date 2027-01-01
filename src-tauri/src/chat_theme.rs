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
  const CLIP_ATTR = 'data-maam-chat-bubble-clip';
  const TEXT_ATTR = 'data-maam-chat-bubble-text';
  const FALLBACK_CLASS = '__maam-chat-theme-fallback';
  // DIAGNOSTIK SEMENTARA (build diag4): overlay kecil pojok kanan bawah
  // menampilkan statistik scan terakhir + sensus elemen teks panjang.
  // Hasil diag3 di app asli: elemen teks pesan (DIV 585x214) dan
  // pembungkus terdekatnya (DIV 619x236) dua-duanya transparan radius 0,
  // jadi background bubble visual digambar di tempat lain (ancestor
  // lebih jauh/pseudo-element/sibling) dan pencarian background tidak
  // akan pernah menemukannya. Build ini beralih ke deteksi text-first:
  // pembungkus teks pesan ditandai dan digaya langsung. Cabut blok DIAG
  // ini setelah Varian D terbukti di screenshot Fai.
  const DIAG_VERSION = 'diag4';
  const DIAG_ID = '__maam_diag';
  let diagStats = null;
  let diagCounting = false;
  const newDiagStats = () => ({
    scanned: 0, marked: 0, roots: 0, shadow: 0,
    iframeSame: 0, iframeCross: 0, opaqueRoundedRejected: 0,
    reasons: {}, errors: 0, vw: 0, rejectedWidths: [], markedWidths: [],
    census: [], textMarked: 0,
  });
  const diagReason = (reason, rect) => {
    if (!diagStats) return;
    diagStats.opaqueRoundedRejected += 1;
    diagStats.reasons[reason] = (diagStats.reasons[reason] || 0) + 1;
    if (reason === 'lebar' && rect && diagStats.rejectedWidths.length < 4) {
      diagStats.rejectedWidths.push(Math.round(rect.width));
    }
  };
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
    const INLINE_PROPS = ['background', 'background-image', 'background-clip',
      'color', 'font-weight', 'font-family', 'text-shadow',
      '-webkit-backdrop-filter', 'backdrop-filter', 'box-shadow',
      'border-radius', 'padding'];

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
        // Bubble berupa baris selebar kontainer yang background-nya
        // terpotong padding/clip: gaya tema harus terpotong sama, kalau
        // tidak seluruh baris jadi berwarna, bukan bubble-nya saja.
        BSEL + '[' + CLIP_ATTR + '="1"] { background-clip: content-box !important;' +
        ' -webkit-backdrop-filter: none !important; backdrop-filter: none !important;' +
        ' box-shadow: none !important; }' +
        // Bubble text-first: pembungkus teks aslinya transparan radius 0
        // (sensus diag3), jadi sudut membulatnya harus dari kita.
        BSEL + '[' + TEXT_ATTR + '="1"] { border-radius: 18px !important; }' +
        // Background bubble yang digambar pseudo-element: matikan, warna
        // tema dipasang di elemennya sendiri.
        '[' + PSEUDO_ATTR + '="1"]::before, [' + PSEUDO_ATTR + '="1"]::after {' +
        ' background: transparent !important; background-image: none !important;' +
        ' box-shadow: none !important; }' +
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
              if (diagStats && diagCounting) diagStats.shadow += 1;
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
                if (diagStats && diagCounting) diagStats.iframeSame += 1;
                if (!seen.has(frameDoc)) {
                  seen.add(frameDoc);
                  roots.push({ node: frameDoc, doc: frameDoc, top: false });
                  walk(frameDoc, frameDoc);
                }
              } else if (diagStats && diagCounting) {
                // contentDocument null = cross-origin (atau belum termuat):
                // bubble di dalamnya tidak terjangkau injeksi sama sekali.
                diagStats.iframeCross += 1;
              }
            }
          } catch (e) {
            if (diagStats && diagCounting && el.tagName === 'IFRAME') diagStats.iframeCross += 1;
          }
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
      delete el.__maamTextFirst;
      delete el.__maamTextPad;
    };

    // Gaya inline !important mengalahkan stylesheet !important Muse
    // (termasuk inline style Muse sendiri), jadi bubble yang sudah
    // terdeteksi pasti berubah warna, bukan kalah spesifisitas.
    const applyInlineBubble = (el) => {
      // Jangan tulis ulang gaya yang sama: mutasi atribut style memicu
      // observer dan scan berputar tanpa henti.
      const clip = el.__maamVisualClip || '';
      const textFirst = !!el.__maamTextFirst;
      const textPad = textFirst && !!el.__maamTextPad;
      const cacheKey = bubbleBgCss() + '|' + clip + '|' +
        (textFirst ? 'text' : '') + (textPad ? '+pad' : '');
      if (el.__maamInlineBg === cacheKey) return;
      el.__maamInlineBg = cacheKey;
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
      // Shorthand background di atas mereset background-clip; pasang lagi
      // sesudahnya. Bubble baris-lebar harus tetap terpotong ke kotak
      // visualnya (content-box), bubble biasa border-box seperti semula.
      el.style.setProperty('background-clip', clip || 'border-box', 'important');
      el.style.setProperty('color', '#fff', 'important');
      el.style.setProperty('font-weight', '600', 'important');
      el.style.setProperty('font-family', bubbleFont, 'important');
      el.style.setProperty('text-shadow', '0 1px 3px rgba(0,0,0,0.45)', 'important');
      // backdrop-filter/box-shadow bekerja di kotak border elemen: untuk
      // bubble baris-lebar itu berarti blur/bayangan selebar kontainer,
      // jadi dimatikan; warna terpotongnya saja yang dipasang.
      const filter = clip ? 'none' : 'blur(14px) saturate(1.35)';
      el.style.setProperty('-webkit-backdrop-filter', filter, 'important');
      el.style.setProperty('backdrop-filter', filter, 'important');
      el.style.setProperty('box-shadow', clip ? 'none' :
        'inset 0 0 0 1px rgba(255,255,255,0.14), 0 4px 24px rgba(0,0,0,0.28)', 'important');
      // Bubble text-first membawa radius (dan padding bila teksnya
      // menempel tepi pembungkus) sendiri; bubble jalur lama radius/
      // padding aslinya tidak disentuh. Nilai asli yang tersimpan
      // dipulihkan untuk properti yang tidak kita pasang, supaya
      // peralihan jalur antar-scan tidak meninggalkan sisa gaya.
      const saved = savedInline.get(el) || {};
      const restoreProp = (prop) => {
        const prev = saved[prop];
        if (prev && prev.value) el.style.setProperty(prop, prev.value, prev.priority);
        else el.style.removeProperty(prop);
      };
      if (textFirst) el.style.setProperty('border-radius', '18px', 'important');
      else restoreProp('border-radius');
      if (textPad) el.style.setProperty('padding', '10px 14px', 'important');
      else restoreProp('padding');
    };

    const clearOverrides = () => {
      collectRoots().forEach((root) => {
        try {
          const st = root.node.querySelector ? root.node.querySelector('#' + STYLE_ID) : null;
          if (st && st.parentNode) st.parentNode.removeChild(st);
          [ATTR, HIDE_ATTR, BUBBLE_ATTR, PSEUDO_ATTR, CLIP_ATTR, TEXT_ATTR].forEach((attr) => {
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
      removeDiag();
    };

    // Kategori + alpha background terhitung. Bubble bisa dicat gradien
    // atau gambar (bukan warna polos), dan warna modern ter-serialisasi
    // sebagai oklch()/color(srgb ... / alpha): semuanya harus terbaca
    // opak bila alpha-nya cukup, dan gradien yang semua stop-nya
    // transparan tidak boleh dihitung opak.
    const parseAlphaToken = (token) => {
      if (token === undefined || token === null) return 1;
      const t = String(token).trim();
      if (!t) return 1;
      return t.endsWith('%') ? parseFloat(t) / 100 : parseFloat(t);
    };
    const colorAlpha = (color) => {
      const c = (color || '').trim().toLowerCase();
      if (!c || c === 'transparent') return 0;
      const slash = c.match(/\/\s*([\d.]+%?)\s*\)/);
      if (slash) return parseAlphaToken(slash[1]);
      const comma = c.match(/^(?:rgba|hsla)\(([^)]+)\)/);
      if (comma) {
        const parts = comma[1].split(',');
        if (parts.length >= 4) return parseAlphaToken(parts[3]);
      }
      return 1;
    };
    const bgInfo = (cs) => {
      if (!cs) return { cat: 'transp', alpha: 0, opaque: false };
      const image = (cs.backgroundImage || '').trim();
      if (image && image !== 'none') {
        if (/url\(/i.test(image)) return { cat: 'gambar', alpha: 1, opaque: true };
        if (/gradient\(/i.test(image)) {
          // Alpha tiap stop warna di gradien; stop tanpa alpha = opak.
          const stops = image.match(/(?:rgba?|hsla?|oklch|oklab|lab|lch|color)\([^)]+\)/gi) || [];
          let maxAlpha = stops.length ? 0 : 1;
          stops.forEach((stop) => {
            maxAlpha = Math.max(maxAlpha, colorAlpha(stop));
          });
          return { cat: 'gradien', alpha: maxAlpha, opaque: maxAlpha > 0.12 };
        }
        return { cat: 'gambar', alpha: 1, opaque: true };
      }
      const alpha = colorAlpha(cs.backgroundColor || '');
      return {
        cat: alpha > 0 ? 'warna' : 'transp',
        alpha,
        opaque: alpha > 0.12,
      };
    };
    const isOpaqueBg = (cs) => bgInfo(cs).opaque;

    const hasDirectText = (el) => {
      for (let n = el.firstChild; n; n = n.nextSibling) {
        if (n.nodeType === 3 && n.textContent && n.textContent.trim().length > 0) return true;
      }
      return false;
    };

    // Radius bisa persen (relatif lebar elemen) atau elips ("18px 12px"):
    // parseFloat mentah membaca 3% sebagai 3px dan bubble gugur radius.
    const radiusPx = (value, rect) => {
      const first = String(value || '0').trim().split(/\s+/)[0] || '0';
      const n = parseFloat(first) || 0;
      if (first.endsWith('%') && rect) return n / 100 * rect.width;
      return n;
    };
    const maxRadius = (cs, rect) => Math.max(
      radiusPx(cs.borderTopLeftRadius, rect),
      radiusPx(cs.borderTopRightRadius, rect),
      radiusPx(cs.borderBottomLeftRadius, rect),
      radiusPx(cs.borderBottomRightRadius, rect));
    // Radius juga bisa datang dari clip-path: inset(0 round 18px).
    const clipPathRadius = (cs, rect) => {
      const m = (cs.clipPath || '').match(/round\s+([\d.]+%?)/i);
      return m ? radiusPx(m[1], rect) : 0;
    };
    // Kotak opak persegi di dalam pembungkus membulat overflow-hidden:
    // sudut visualnya dipotong pembungkus, jadi radius pembungkus yang
    // berlaku. Tanpa ini bubble seperti itu gugur di cek radius dan
    // tidak pernah masuk kolam opak-radius diagnostik.
    const ancestorRadius = (el, gcs) => {
      let node = el.parentElement;
      for (let depth = 0; node && depth < 4; depth += 1) {
        try {
          const acs = gcs(node);
          const ar = node.getBoundingClientRect();
          const r = Math.max(maxRadius(acs, ar), clipPathRadius(acs, ar));
          const clips = /hidden|clip|auto|scroll/.test(
            (acs.overflow || '') + ' ' + (acs.overflowX || '') + ' ' + (acs.overflowY || ''));
          if (r >= 6 && (clips || Math.abs(ar.width - el.getBoundingClientRect().width) <= ar.width * 0.15)) {
            return r;
          }
        } catch (e) { /* lanjut ke ancestor berikutnya */ }
        node = node.parentElement ||
          (node.getRootNode && node.getRootNode().host) || null;
      }
      return 0;
    };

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

    // Kotak visual bubble bisa lebih sempit dari rect elemennya: baris
    // pesan selebar kontainer yang background-nya terpotong padding
    // (background-clip: content-box), clip-path inset, atau padding
    // horizontal besar. Diagnostik diag1 di app asli: scan 1309, mark 1,
    // hanya 2 elemen opak-beradius ditolak dan dua-duanya 'lebar' — bubble
    // visual yang terlihat tidak punya elemen anak opak-beradius lain,
    // jadi bubble itu sendiri adalah elemen lebar tersebut. Lebar yang
    // dinilai harus lebar visualnya, dan gaya tema dipasang terpotong
    // dengan cara yang sama (CLIP_ATTR/background-clip content-box).
    const visualBox = (rect, cs, vw) => {
      const px = (v) => parseFloat(v || '0') || 0;
      const padL = px(cs.paddingLeft), padR = px(cs.paddingRight);
      const padT = px(cs.paddingTop), padB = px(cs.paddingBottom);
      const borL = px(cs.borderLeftWidth), borR = px(cs.borderRightWidth);
      const borT = px(cs.borderTopWidth), borB = px(cs.borderBottomWidth);
      let insetL = 0, insetR = 0, insetT = 0, insetB = 0;
      let clip = '';
      const bgClip = (cs.backgroundClip || '').split(',')[0].trim();
      if (bgClip === 'content-box') {
        insetL = padL + borL; insetR = padR + borR;
        insetT = padT + borT; insetB = padB + borB;
        clip = 'content-box';
      } else if (bgClip === 'padding-box') {
        insetL = borL; insetR = borR; insetT = borT; insetB = borB;
        clip = 'padding-box';
      }
      const clipPath = cs.clipPath || '';
      const insetMatch = clipPath.match(/^inset\(([^)]+)\)/);
      if (insetMatch) {
        const parts = insetMatch[1].split(/\s+round\s+/)[0].trim().split(/\s+/);
        const val = (token, basis) => token.endsWith('%')
          ? parseFloat(token) / 100 * basis : parseFloat(token) || 0;
        const t = val(parts[0], rect.height);
        const r = val(parts.length > 1 ? parts[1] : parts[0], rect.width);
        const b = val(parts.length > 2 ? parts[2] : parts[0], rect.height);
        const l = val(parts.length > 3 ? parts[3] : (parts.length > 1 ? parts[1] : parts[0]), rect.width);
        insetL = Math.max(insetL, l); insetR = Math.max(insetR, r);
        insetT = Math.max(insetT, t); insetB = Math.max(insetB, b);
        if (l + r > 0) clip = clip || 'content-box';
      }
      let width = rect.width - insetL - insetR;
      let height = rect.height - insetT - insetB;
      // Baris terlalu lebar tanpa clip eksplisit, tapi padding horizontal
      // besar menyisakan kotak konten selebar bubble: background aslinya
      // pasti terpotong dengan cara lain (gradien/clip), jadi nilai dan
      // gaya tema sama-sama memakai kotak kontennya.
      if (!clip && rect.width > vw * 0.97 && padL + padR >= vw * 0.08) {
        const contentWidth = rect.width - padL - padR - borL - borR;
        if (contentWidth >= 48 && contentWidth <= vw * 0.92) {
          width = contentWidth;
          height = rect.height - padT - padB - borT - borB;
          clip = 'content-box';
        }
      }
      return { width, height, clip };
    };

    // Bubble pesan: kotak membulat berisi teks, lebar sebagian layar.
    // Bubble asli Muse hampir selalu mengandung tombol aksi kecil, tautan,
    // atau lampiran media, jadi keberadaan button/a TIDAK boleh menggugurkan
    // kandidat. Yang tetap tidak pernah ditandai: dialog, composer,
    // pop-up opsi/menu, chrome header/nav/sidebar, dan elemen berisi
    // kontrol form.
    // Mengembalikan { ok, reason, opaque, radius, pseudoBg }: reason
    // dipakai overlay diagnostik untuk menghitung kenapa elemen opak
    // beradius ditolak, supaya penyebab bubble asli lolos terlihat dari
    // screenshot, bukan ditebak.
    const isBubbleLike = (el, rect, cs, vw, vh, gcs) => {
      let radius = Math.max(maxRadius(cs, rect), clipPathRadius(cs, rect));
      // Elemen yang sempat ditandai backdrop tampak transparan karena
      // tanda itu sendiri; bila beradius dan berisi teks, nilai opak
      // lagi supaya scan berikutnya bisa memulihkannya jadi bubble
      // (tanda backdrop-nya lalu dicabut fase backdrop).
      let opaque = isOpaqueBg(cs) || el.hasAttribute(BUBBLE_ATTR) ||
        (el.hasAttribute(ATTR) && radius >= 6 &&
          (el.textContent || '').trim().length >= 2);
      let pseudoBg = false;
      let pseudoInsetX = 0;
      if ((!opaque || radius < 6) && rect.width >= 24 && rect.height >= 16) {
        for (const pseudo of ['::before', '::after']) {
          const pcs = gcs(el, pseudo);
          if (pcs && isOpaqueBg(pcs)) {
            pseudoBg = true;
            opaque = true;
            radius = Math.max(radius, maxRadius(pcs, rect), clipPathRadius(pcs, rect));
            // Pseudo-element bubble bisa di-inset dari baris lebar
            // (left/right besar): lebar visualnya rect dikurangi inset.
            const pl = parseFloat(pcs.left || '0') || 0;
            const pr = parseFloat(pcs.right || '0') || 0;
            if (pl + pr > 0) pseudoInsetX = pl + pr;
            break;
          }
        }
      }
      if (opaque && radius < 6) {
        radius = Math.max(radius, ancestorRadius(el, gcs));
      }
      const visual = visualBox(rect, cs, vw);
      if (pseudoBg && pseudoInsetX > 0 && rect.width - pseudoInsetX < visual.width) {
        visual.width = rect.width - pseudoInsetX;
        visual.clip = visual.clip || 'content-box';
      }
      const verdict = (ok, reason) => ({ ok, reason, opaque, radius, pseudoBg,
        visualWidth: visual.width, visualHeight: visual.height, clip: visual.clip });
      // Kotak konten bubble terpotong bisa lebih kecil dari bubble utuh
      // (teks pendek satu baris), jadi ambang minimumnya lebih rendah.
      if (visual.width < (visual.clip ? 24 : 48) || visual.width > vw * 0.97) {
        return verdict(false, 'lebar');
      }
      if (visual.height < (visual.clip ? 16 : 24) || rect.height > vh * 2) {
        return verdict(false, 'tinggi');
      }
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
        if (br.width >= visual.width * 0.7) stackedLabelled += 1;
      });
      if (stackedLabelled >= 3) return verdict(false, 'popup-opsi');
      el.__maamPseudoBg = pseudoBg;
      el.__maamVisualClip = visual.clip;
      return verdict(true, null);
    };

    // Elemen yang tidak pernah jadi bubble itu sendiri (chip/tombol/link/
    // media/form), walau bentuknya membulat dan opak.
    const NON_BUBBLE_TAGS = new Set(['BUTTON', 'A', 'INPUT', 'SELECT', 'TEXTAREA',
      'LABEL', 'SUMMARY', 'IMG', 'VIDEO', 'CANVAS', 'SVG', 'PATH', 'IFRAME',
      'SCRIPT', 'STYLE', 'LINK', 'META', 'HEAD', 'HTML', 'BODY', 'BR', 'HR',
      'OPTION', 'PROGRESS', 'METER', 'AUDIO', 'SOURCE', 'TRACK', 'MAP', 'AREA']);

    // Deteksi text-first (diag4): sensus diag3 membuktikan elemen teks
    // pesan dan pembungkus terdekatnya transparan radius 0 — background
    // bubble visual digambar di ancestor jauh/pseudo-element/sibling,
    // jadi mencarinya dari background tidak akan ketemu. Jalur ini
    // menandai pembungkus teks pesannya langsung dan memasang gaya
    // Varian D (termasuk radius/padding sendiri) apa pun background
    // aslinya. Benih = elemen terkecil yang teksnya kebanyakan teks
    // langsung/paragraf (bukan kontainer daftar chat yang anak-anaknya
    // baris pesan), lalu naik ke pembungkus terluar yang masih seukuran
    // pesan itu (teks tidak membengkak, lebar tidak melompat).
    const textFirstCandidates = (els, vw, vh, gcs) => {
      const textOf = (el) => (el.textContent || '').trim();
      const carrierRatio = (el, total) => {
        if (!total) return 0;
        let carried = 0;
        for (let n = el.firstChild; n; n = n.nextSibling) {
          if (n.nodeType === 3) carried += (n.textContent || '').trim().length;
          else if (n.nodeType === 1 &&
              /^(P|H[1-6]|LI|BLOCKQUOTE|PRE|SPAN|STRONG|EM|CODE)$/.test(n.tagName)) {
            carried += textOf(n).length;
          }
        }
        return carried / total;
      };
      const parentOf = (el) => el.parentElement ||
        (el.getRootNode && el.getRootNode().host) || null;
      const seeds = [];
      for (let i = 0; i < els.length; i += 1) {
        const el = els[i];
        try {
          if (!el || el.nodeType !== 1 || el.id === DIAG_ID) continue;
          if (NON_BUBBLE_TAGS.has(el.tagName)) continue;
          const role = el.getAttribute && el.getAttribute('role');
          if (role === 'button' || role === 'link' || role === 'tab' ||
              role === 'menuitem' || role === 'option') continue;
          if (el.closest('button, a, [role="button"], [role="link"],' +
              ' [role="dialog"], [aria-modal="true"], [role="menu"],' +
              ' [role="listbox"], form, [contenteditable="true"]')) continue;
          if (el.querySelector('input, textarea, select,' +
              ' [contenteditable="true"], [role="option"], [role="menuitem"]')) continue;
          const text = textOf(el);
          if (text.length < 2) continue;
          const rect = el.getBoundingClientRect();
          if (!rect || rect.width < 36 || rect.width > vw * 0.97 ||
              rect.height < 14 || rect.height > vh * 2.5 ||
              rect.bottom < 48) continue;
          const cs = gcs(el);
          if (!cs || cs.display === 'none' || cs.visibility === 'hidden') continue;
          if (inExcludedZone(el, vw, vh)) continue;
          // Benih teks pendek (bubble user) harus polos: chip saran/
          // tombol berlabel bukan pesan. Benih panjang boleh berisi
          // tombol aksi/media seperti bubble asli.
          if (text.length < 60 &&
              (rect.height > 100 || rect.width > vw * 0.75 ||
               el.querySelector('button, a, [role="button"]'))) continue;
          if (carrierRatio(el, text.length) < 0.6) continue;
          // Terkecil yang memuat teksnya: anak yang memuat hampir semua
          // teks adalah benih yang sebenarnya.
          let hasInner = false;
          for (let c = 0; c < el.children.length; c += 1) {
            const child = el.children[c];
            if (textOf(child).length >= text.length * 0.85 &&
                child.getBoundingClientRect().width >= 36) {
              hasInner = true;
              break;
            }
          }
          if (!hasInner) seeds.push({ el, rect, textLen: text.length });
        } catch (e) { if (diagStats) diagStats.errors += 1; }
      }
      // Naik ke pembungkus pesan: berhenti sebelum ancestor yang memuat
      // pesan lain (teks membengkak), melebar jadi kontainer, atau masuk
      // zona chrome/form. Inilah yang memilih DIV 619 dari sensus diag3,
      // bukan baris/kontainer daftar chat di atasnya.
      const wrapSeed = (seed) => {
        let best = seed.el;
        let bestRect = seed.rect;
        let node = parentOf(seed.el);
        for (let depth = 0; node && depth < 6; depth += 1) {
          if (node.tagName === 'BODY' || node.tagName === 'HTML') break;
          const rect = node.getBoundingClientRect();
          const textLen = textOf(node).length;
          if (!rect || rect.width > vw * 0.97 || rect.height > vh * 2.5) break;
          if (textLen > seed.textLen * 1.35 + 60) break;
          // Pembungkus bubble hanya sedikit lebih besar dari teksnya
          // (sensus: 585 -> 619). Ancestor yang jauh lebih lebar/tinggi
          // adalah baris/kontainer daftar, bukan bubble.
          if (rect.width > seed.rect.width + 72) break;
          if (rect.height > seed.rect.height + 72) break;
          if (inExcludedZone(node, vw, vh)) break;
          if (node.querySelector('input, textarea, select,' +
              ' [contenteditable="true"], [role="option"], [role="menuitem"]')) break;
          // Pembungkus yang sudah memberi inset cukup dan ancestor
          // berikutnya seukuran persis: berhenti di pembungkus terdalam,
          // jangan naik ke baris/kontainer seukuran bubble.
          if (best !== seed.el && bestRect.width >= seed.rect.width + 16 &&
              rect.width <= bestRect.width + 4 &&
              rect.height <= bestRect.height + 4) break;
          best = node;
          bestRect = rect;
          node = parentOf(node);
        }
        return best;
      };
      let candidates = seeds.map((seed) => {
        const el = wrapSeed(seed);
        return { el, rect: el.getBoundingClientRect(),
          seedRects: [seed.rect], textLen: textOf(el).length };
      });
      // Dedupe pembungkus yang sama (beberapa paragraf satu pesan).
      const byEl = new Map();
      candidates.forEach((cand) => {
        const prev = byEl.get(cand.el);
        if (prev) prev.seedRects.push(...cand.seedRects);
        else byEl.set(cand.el, cand);
      });
      candidates = [...byEl.values()];
      // Kandidat di dalam kandidat lain (chip di dalam bubble panjang)
      // bukan bubble terpisah.
      candidates = candidates.filter((cand) => !candidates.some((other) =>
        other !== cand && other.el.contains(cand.el)));
      // Paragraf bertumpuk selebar sama (c1+c2 sensus diag3 adalah satu
      // bubble visual) digabung ke ancestor bersama supaya tidak ada
      // jahitan radius di tengah bubble.
      const lca = (a, b) => {
        const chain = new Set();
        for (let n = a; n; n = parentOf(n)) chain.add(n);
        for (let n = b; n; n = parentOf(n)) if (chain.has(n)) return n;
        return null;
      };
      let merged = true;
      while (merged) {
        merged = false;
        candidates.sort((a, b) => a.rect.top - b.rect.top);
        outer:
        for (let i = 0; i < candidates.length; i += 1) {
          for (let j = i + 1; j < candidates.length; j += 1) {
            const a = candidates[i], b = candidates[j];
            const gap = b.rect.top - a.rect.bottom;
            if (Math.abs(a.rect.left - b.rect.left) > 8 ||
                Math.abs(a.rect.width - b.rect.width) > 8 ||
                gap < -6 || gap > 28) continue;
            const common = lca(a.el, b.el);
            if (!common || common.tagName === 'BODY' || common.tagName === 'HTML') continue;
            const cr = common.getBoundingClientRect();
            if (cr.width > Math.max(a.rect.width, b.rect.width) + 28) continue;
            if (cr.height > a.rect.height + b.rect.height + gap + 56) continue;
            if (textOf(common).length > (a.textLen + b.textLen) * 1.25 + 60) continue;
            if (inExcludedZone(common, vw, vh)) continue;
            candidates.splice(j, 1);
            candidates.splice(i, 1);
            candidates.push({ el: common, rect: cr,
              seedRects: [...a.seedRects, ...b.seedRects],
              textLen: textOf(common).length });
            merged = true;
            break outer;
          }
        }
      }
      const result = new Map();
      candidates.forEach((cand) => result.set(cand.el, cand));
      return result;
    };

    const scanRoot = (root) => {
      const view = root.doc.defaultView || window;
      const vw = view.innerWidth || window.innerWidth || 1000;
      const vh = view.innerHeight || window.innerHeight || 700;
      if (diagStats && root.top) diagStats.vw = vw;
      // getComputedStyle harus milik view pemilik elemen (iframe).
      const gcs = view.getComputedStyle.bind(view);
      ensureStyleIn(root);

      // 1) Kumpulkan bubble dulu (yang paling luar menang, supaya lampiran
      // media/kartu kecil di dalam bubble tidak merebut tanda dari bubble
      // induknya), supaya scan backdrop tidak pernah menelanjangi elemen
      // berisi teks pesan. Semua elemen dipindai, bukan hanya div: bubble
      // bisa berupa span/p/custom element. Satu elemen aneh yang melempar
      // error tidak boleh membatalkan seluruh scan.
      const bubbleCandidates = [];
      const bubbleEls = root.node.querySelectorAll('*');
      for (let i = 0; i < bubbleEls.length; i += 1) {
        const el = bubbleEls[i];
        try {
          if (!el || el.nodeType !== 1 || el.id === DIAG_ID) continue;
          if (diagStats) diagStats.scanned += 1;
          if (NON_BUBBLE_TAGS.has(el.tagName)) {
            el.__maamDiagReason = 'saring-tag';
            continue;
          }
          const role = el.getAttribute && el.getAttribute('role');
          if (role === 'button' || role === 'link' || role === 'tab' ||
              role === 'menuitem' || role === 'option') {
            el.__maamDiagReason = 'saring-role';
            continue;
          }
          const rect = el.getBoundingClientRect();
          if (!rect || rect.width <= 0 || rect.height <= 0) {
            el.__maamDiagReason = 'rect0';
            continue;
          }
          const cs = gcs(el);
          if (!cs || cs.display === 'none' || cs.visibility === 'hidden') {
            el.__maamDiagReason = 'sembunyi';
            continue;
          }
          const verdict = isBubbleLike(el, rect, cs, vw, vh, gcs);
          el.__maamDiagReason = verdict.ok ? 'ok' : verdict.reason;
          if (verdict.ok) {
            bubbleCandidates.push({ el,
              area: verdict.visualWidth * verdict.visualHeight,
              rectWidth: rect.width, vw,
              visualWidth: verdict.visualWidth,
              textLen: (el.textContent || '').trim().length,
              opaque: verdict.opaque, radius: verdict.radius });
          } else if (verdict.opaque && verdict.radius >= 6) {
            // Inilah kolam yang seharusnya berisi bubble asli Muse:
            // opak + beradius tapi ditolak. Alasannya yang dicari.
            diagReason(verdict.reason, rect);
          }
        } catch (e) {
          if (diagStats) diagStats.errors += 1;
        }
      }
      bubbleCandidates.sort((a, b) => b.area - a.area);
      const bubbleSet = new Set();
      for (const cand of bubbleCandidates) {
        let insideChosenBubble = false;
        bubbleSet.forEach((chosen) => {
          if (chosen.contains(cand.el)) insideChosenBubble = true;
        });
        if (insideChosenBubble) {
          if (cand.opaque && cand.radius >= 6) diagReason('di-dalam-bubble');
          continue;
        }
        // Pembungkus lebar tidak boleh merebut tanda dari bubble visual
        // di dalamnya: bila kandidat anak memuat hampir semua teks
        // pembungkus dan jauh lebih sempit, anak itulah bubble-nya.
        // Lampiran media/kartu kecil tidak memuat teks pesan, jadi tidak
        // bisa merebut tanda dari bubble induknya dengan aturan ini.
        const superseded = bubbleCandidates.some((inner) =>
          inner !== cand && cand.el.contains(inner.el) &&
          inner.textLen >= cand.textLen * 0.6 &&
          inner.area < cand.area * 0.85 &&
          (cand.rectWidth > cand.vw * 0.9 || cand.area > inner.area * 1.6));
        if (!superseded) bubbleSet.add(cand.el);
      }
      // Gabung jalur text-first: pembungkus teks pesan ditandai walau
      // background-nya transparan. Bila bubble jalur lama sudah menandai
      // ancestor-nya, teks tidak ditandai dobel; bila tanda lama ada di
      // dalam pembungkus teks (pill kecil), pembungkus teks yang menang.
      const textChosen = new Set();
      try {
        const textMap = textFirstCandidates(bubbleEls, vw, vh, gcs);
        textMap.forEach((cand, el) => {
          let insideOld = false;
          let oldAncestor = null;
          bubbleSet.forEach((chosen) => {
            if (chosen !== el && chosen.contains(el)) {
              insideOld = true;
              oldAncestor = chosen;
            }
          });
          // chosen === el (atau ancestor yang scan sebelumnya ditandai
          // text-first) berarti gaya kita sendiri membuatnya lolos
          // jalur lama; klasifikasinya harus tetap text-first, bukan
          // gugur dan kehilangan radius/padding di scan berikutnya.
          if (insideOld) {
            if (oldAncestor && oldAncestor.__maamTextFirst &&
                !textChosen.has(oldAncestor)) {
              textChosen.add(oldAncestor);
              if (diagStats) diagStats.textMarked += 1;
            }
            return;
          }
          [...bubbleSet].forEach((chosen) => {
            if (el.contains(chosen)) bubbleSet.delete(chosen);
          });
          const rect = el.getBoundingClientRect();
          const insetL = Math.min(...cand.seedRects.map((r) => r.left - rect.left));
          const insetR = Math.min(...cand.seedRects.map((r) => rect.right - r.right));
          const insetT = Math.min(...cand.seedRects.map((r) => r.top - rect.top));
          const insetB = Math.min(...cand.seedRects.map((r) => rect.bottom - r.bottom));
          el.__maamTextFirst = true;
          // Lengket selama ter-mark: padding yang kita pasang sendiri
          // tidak boleh membuat scan berikutnya mencabutnya (osilasi).
          el.__maamTextPad = !!el.__maamTextPad ||
            insetL < 10 || insetR < 10 || insetT < 6 || insetB < 6;
          el.__maamVisualClip = '';
          el.__maamPseudoBg = false;
          bubbleSet.add(el);
          textChosen.add(el);
          if (diagStats) diagStats.textMarked += 1;
        });
      } catch (e) { if (diagStats) diagStats.errors += 1; }
      bubbleSet.forEach((el) => {
        if (!textChosen.has(el)) {
          delete el.__maamTextFirst;
          delete el.__maamTextPad;
        }
      });
      if (diagStats) {
        diagStats.marked += bubbleSet.size;
        [...bubbleSet]
          .map((el) => Math.round(el.getBoundingClientRect().width))
          .sort((a, b) => b - a)
          .slice(0, 4)
          .forEach((w) => diagStats.markedWidths.push(w));
      }

      // Terapkan tanda bubble segera, sebelum scan backdrop: kegagalan di
      // fase backdrop tidak boleh membatalkan penandaan bubble.
      root.node.querySelectorAll('[' + BUBBLE_ATTR + ']').forEach((el) => {
        if (!bubbleSet.has(el)) {
          restoreInline(el);
          el.removeAttribute(BUBBLE_ATTR);
          el.removeAttribute(PSEUDO_ATTR);
          el.removeAttribute(CLIP_ATTR);
          el.removeAttribute(TEXT_ATTR);
        }
      });
      bubbleSet.forEach((el) => {
        el.setAttribute(BUBBLE_ATTR, '1');
        if (el.__maamPseudoBg) el.setAttribute(PSEUDO_ATTR, '1');
        else el.removeAttribute(PSEUDO_ATTR);
        if (el.__maamVisualClip) el.setAttribute(CLIP_ATTR, '1');
        else el.removeAttribute(CLIP_ATTR);
        if (el.__maamTextFirst) el.setAttribute(TEXT_ATTR, '1');
        else el.removeAttribute(TEXT_ATTR);
        applyInlineBubble(el);
      });

      // Sensus diag4: elemen teks panjang terkecil (isi pesan) + ancestor
      // menarik terdekatnya, untuk memverifikasi pembungkus teksnya
      // sekarang ter-mark jalur text-first.
      if (diagStats) {
        try {
          const describe = (node) => {
            const r = node.getBoundingClientRect();
            const ncs = gcs(node);
            const info = bgInfo(ncs);
            const rad = Math.round(Math.max(
              maxRadius(ncs, r), clipPathRadius(ncs, r)));
            const role = node.getAttribute && node.getAttribute('role');
            const clipShort = ((ncs.backgroundClip || 'border-box')
              .split(',')[0].trim().replace('-box', ''));
            const reason = bubbleSet.has(node) ? 'MARK'
              : (node.__maamDiagReason === 'ok' ? 'ok-kalah'
                : (node.__maamDiagReason || '?'));
            return node.tagName + (role ? '[' + role + ']' : '') + ' ' +
              Math.round(r.width) + 'x' + Math.round(r.height) +
              ' r' + rad + ' bg:' + info.cat +
              (info.alpha < 0.99 ? ' a' + info.alpha.toFixed(2) : '') +
              ' clip:' + clipShort +
              (ncs.clipPath && ncs.clipPath !== 'none' ? ' cp:ya' : '') +
              ' -> ' + reason;
          };
          const seeds = [];
          for (let i = 0; i < bubbleEls.length; i += 1) {
            const el = bubbleEls[i];
            if (!el || el.nodeType !== 1 || el.id === DIAG_ID) continue;
            // Popup/dialog/composer bukan isi pesan; sensus jangan
            // tercemar elemen itu (bubble tidak hidup di dalamnya).
            if (el.closest('[role="dialog"], [aria-modal="true"],' +
                ' [role="menu"], [role="listbox"], form,' +
                ' [contenteditable="true"]')) continue;
            if (el.querySelector('input, textarea, [contenteditable="true"]')) continue;
            const text = (el.textContent || '').trim();
            if (text.length < 60) continue;
            const rect = el.getBoundingClientRect();
            if (!rect || rect.width < 180 || rect.height < 20 ||
                rect.height > vh) continue;
            const cs = gcs(el);
            if (!cs || cs.display === 'none' || cs.visibility === 'hidden') continue;
            // Elemen terkecil yang memuat teksnya: anak yang memuat
            // hampir semua teks adalah wadah pesan yang sebenarnya.
            let hasInner = false;
            for (let c = 0; c < el.children.length; c += 1) {
              const child = el.children[c];
              const childText = (child.textContent || '').trim();
              if (childText.length >= text.length * 0.85 &&
                  child.getBoundingClientRect().width >= 180) {
                hasInner = true;
                break;
              }
            }
            if (!hasInner) {
              seeds.push({ el, textLen: text.length,
                key: text.slice(0, 40) + '|' + text.slice(-24) });
            }
          }
          // Seed yang belum ter-mark (dirinya/ancestor menariknya)
          // didahulukan: itulah bubble yang gagal, bukan yang berhasil.
          for (const seed of seeds) {
            seed.ancestor = null;
            let node = seed.el.parentElement ||
              (seed.el.getRootNode && seed.el.getRootNode().host) || null;
            for (let depth = 0; node && depth < 8; depth += 1) {
              if (node.tagName === 'BODY' || node.tagName === 'HTML') break;
              const acs = gcs(node);
              const ar = node.getBoundingClientRect();
              const interesting = bgInfo(acs).opaque ||
                Math.max(maxRadius(acs, ar), clipPathRadius(acs, ar)) >= 6 ||
                bubbleSet.has(node) ||
                (node.__maamDiagReason || '').startsWith('saring');
              if (interesting) { seed.ancestor = node; break; }
              node = node.parentElement ||
                (node.getRootNode && node.getRootNode().host) || null;
            }
            seed.marked = bubbleSet.has(seed.el) ||
              (seed.ancestor && bubbleSet.has(seed.ancestor));
          }
          seeds.sort((a, b) =>
            (a.marked === b.marked ? b.textLen - a.textLen : (a.marked ? 1 : -1)));
          const seenKeys = new Set();
          for (const seed of seeds) {
            if (diagStats.census.length >= 2) break;
            if (seenKeys.has(seed.key)) continue;
            seenKeys.add(seed.key);
            const lines = ['c' + (diagStats.census.length + 1) + ' ' + describe(seed.el)];
            if (seed.ancestor) lines.push('  ^ ' + describe(seed.ancestor));
            diagStats.census.push(lines.join('\n'));
          }
        } catch (e) { diagStats.errors += 1; }
      }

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
          // Kotak beradius berisi teks adalah bubble/kartu, bukan
          // backdrop chrome: menandainya transparan membuat bubble
          // hilang dan scan berikutnya menolaknya sebagai transparan.
          if (maxRadius(cs, rect) >= 6 && (el.innerText || '').trim().length >= 2) continue;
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
    };

    // Overlay diagnostik: hanya di frame teratas, tidak menerima klik,
    // teksnya hanya ditulis ulang bila berubah (mutasi teksnya sendiri
    // tidak boleh memicu scan berputar).
    const renderDiag = () => {
      if (!cfg || !diagStats || window !== window.top || !document.body) return;
      const topReasons = Object.entries(diagStats.reasons)
        .sort((a, b) => b[1] - a[1]).slice(0, 5)
        .map(([reason, n]) => reason + '×' + n).join(' ');
      const text =
        'MAAM-' + DIAG_VERSION + ' ' + cfg.id + '\n' +
        'scan ' + diagStats.scanned + ' · mark ' + diagStats.marked +
        ' (text ' + diagStats.textMarked + ') · root ' + diagStats.roots + '\n' +
        'shadow ' + diagStats.shadow + ' · iframe ' +
        diagStats.iframeSame + '/' + diagStats.iframeCross + ' (sama/cross)\n' +
        'opak-radius ditolak ' + diagStats.opaqueRoundedRejected +
        (diagStats.errors ? ' · error ' + diagStats.errors : '') + '\n' +
        (topReasons || 'tanpa penolakan') + '\n' +
        'vw ' + diagStats.vw + ' · tolakW ' +
        (diagStats.rejectedWidths.join(',') || '-') + ' · markW ' +
        (diagStats.markedWidths.join(',') || '-') +
        (diagStats.census.length ? '\n' + diagStats.census.join('\n') : '\ncensus kosong');
      let box = document.getElementById(DIAG_ID);
      if (!box) {
        box = document.createElement('div');
        box.id = DIAG_ID;
        box.style.cssText = 'position:fixed;right:8px;bottom:8px;z-index:2147483647;' +
          'pointer-events:none;background:rgba(0,0,0,0.82);color:#7CFC9A;' +
          'font:10px/1.5 ui-monospace,Consolas,monospace;padding:6px 8px;' +
          'border-radius:8px;white-space:pre;max-width:380px;';
        document.body.appendChild(box);
      }
      if (box.textContent !== text) box.textContent = text;
      window.__maamDiagStats = diagStats;
    };

    const removeDiag = () => {
      const box = document.getElementById(DIAG_ID);
      if (box && box.parentNode) box.parentNode.removeChild(box);
      diagStats = null;
      delete window.__maamDiagStats;
    };

    const scanBackdrops = () => {
      if (!cfg || !isMuseHost() || !document.body) return;
      diagStats = newDiagStats();
      diagCounting = true;
      const roots = collectRoots();
      diagCounting = false;
      diagStats.roots = roots.length;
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
            const obs = new MutationObserver((records) => {
              // Mutasi overlay diagnostik sendiri bukan alasan scan ulang.
              const relevant = records.some((r) =>
                !(r.target && r.target.closest && r.target.closest('#' + DIAG_ID)));
              if (relevant) scheduleScan();
            });
            obs.observe(observeTarget, {
              childList: true, subtree: true, attributes: true,
              attributeFilter: ['class', 'style', 'hidden'],
            });
            observers.set(root.node, obs);
          } catch (e) { /* root tidak bisa diobserve: safety timer menutup */ }
        }
      });
      try { renderDiag(); } catch (e) { /* diagnostik tidak boleh mengganggu */ }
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
    // Overlay diagnostik sementara harus ada di build ini.
    assert!(js.contains("MAAM-"));
    assert!(js.contains("diag4"));
    assert!(js.contains("data-maam-chat-bubble-text"));
    assert!(js.contains("census"));
    assert!(js.contains("__maam_diag"));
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
