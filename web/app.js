const FALLBACK_VIDEOS = [
  { id: 1, video_id: "6XiivLYWBdk", title: "CRAZY MAN CHASING ME THROUGH A HOTEL【At Dead of Night】", category: "Horror & Thrillers", published: "2026-12-18", duration_mins: 155, summary: "Late-night horror hotel survival in At Dead of Night." },
  { id: 2, video_id: "NEBgsK8yx_c", title: "LET ME OUT【Am I Nima】", category: "Horror & Thrillers", published: "2026-12-16", duration_mins: 120, summary: "Creepy psychological thriller playthrough of Am I Nima." },
  { id: 3, video_id: "_UaD301SW6k", title: "I think something is watching us...【Terrible Lizards】", category: "Horror & Thrillers", published: "2026-12-02", duration_mins: 110, summary: "Spooky dinosaur horror run in Terrible Lizards." },
  { id: 4, video_id: "Rn-iJszuiNg", title: "Defeating Ganondorf!! (with horses)【Ocarina of Time REMAKE】", category: "Zelda & Action", published: "2026-12-02", duration_mins: 165, summary: "5.4k+ view finale defeating Ganondorf in Ocarina of Time REMAKE." },
  { id: 5, video_id: "easE4jghLG0", title: "Challenging The Bosses!!【Ocarina of Time REMAKE】", category: "Zelda & Action", published: "2026-12-11", duration_mins: 140, summary: "King-rank boss dinosaur takes on the Ocarina of Time REMAKE bosses." },
  { id: 6, video_id: "gOokrAH8HXc", title: "EVADE THE HELICOPTER!!!【Project Zomboid】", category: "Zelda & Action", published: "2026-11-22", duration_mins: 150, summary: "Chaotic survival stream dodging the helicopter event in Project Zomboid." },
  { id: 7, video_id: "avpXONiCpJ0", title: "Don't move. Chio is drawing you.", category: "Art & Cozy", published: "2026-11-26", duration_mins: 125, summary: "6.7k+ view live animator drawing session with the pogchomp army." },
  { id: 8, video_id: "oo3wxVmXHMY", title: "Decorating Our Tree!!! 🎄", category: "Art & Cozy", published: "2026-12-19", duration_mins: 105, summary: "Cozy holiday tree decorating stream with chat." },
];

const FALLBACK_PROMPTS = [
  "Sketch a tiny King-Rank Boss Dino wearing a crown and post with #Dinosartist!",
  "Drop #ChiOnline in chat and survive a horror hotel chase without screaming",
  "Challenge Ganondorf in Ocarina of Time REMAKE with horse power only",
  "Clip the funniest silly-thing moment and tag #BitesizedChio",
  "Share a cozy dino meme in the pogchomp army with #Chiheehee",
  "Evade the Project Zomboid helicopter while organizing your base inventory",
  "Freeze! Chio is drawing you — pick your best pogchomp pose for the canvas",
  "Queue a late-night Stellarverse Productions VOD and hydrate with the army 🦖",
];

let wasm = null;
const badge = document.getElementById("wasm-badge");

try {
  wasm = await import("./pkg/chiochompi_wasm.js");
  await wasm.default();
  if (badge) {
    badge.textContent = "Rust + WASM Active";
    badge.classList.add("active");
  }
} catch (err) {
  console.info("WASM unavailable locally, using JS fallback:", err.message);
  wasm = null;
  if (badge) badge.textContent = "JS Fallback Mode";
}

const getVideos = (category, query) => {
  if (wasm) return JSON.parse(wasm.videos_json(category, query));
  const q = query.trim().toLowerCase();
  return FALLBACK_VIDEOS.filter((v) => {
    const catOk = category === "All" || v.category === category;
    if (!catOk) return false;
    if (!q) return true;
    return (
      v.title.toLowerCase().includes(q) ||
      v.category.toLowerCase().includes(q) ||
      v.summary.toLowerCase().includes(q)
    );
  });
};

const getWatchlistSummary = (ids) => {
  if (wasm) return JSON.parse(wasm.watchlist_summary_json(ids.join(",")));
  const uniq = [...new Set(ids)].filter((id) => FALLBACK_VIDEOS.some((v) => v.id === id));
  const total_mins = uniq.reduce(
    (sum, id) => sum + (FALLBACK_VIDEOS.find((v) => v.id === id)?.duration_mins || 0),
    0
  );
  return { count: uniq.length, total_mins };
};

const getPrompt = (seed) =>
  wasm ? wasm.dino_prompt(seed) : FALLBACK_PROMPTS[seed % FALLBACK_PROMPTS.length];

const STORAGE_KEY = "chiochompi_watchlist_v1";
const CATEGORIES = ["All", "Horror & Thrillers", "Zelda & Action", "Art & Cozy"];

let currentCategory = "All";
let currentQuery = "";
let promptSeed = Math.floor(Date.now() / 86400000);
let watchlist = [];

try {
  const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) || "[]");
  if (Array.isArray(saved)) watchlist = saved.filter((n) => Number.isInteger(n));
} catch {
  watchlist = [];
}

const tabsEl = document.getElementById("tabs");
const gridEl = document.getElementById("video-grid");
const searchEl = document.getElementById("search");
const countEl = document.getElementById("watchlist-count");
const minsEl = document.getElementById("watchlist-mins");
const clearBtn = document.getElementById("clear-watchlist");
const promptEl = document.getElementById("prompt-text");
const rollBtn = document.getElementById("roll-prompt");

function saveWatchlist() {
  try {
    localStorage.setItem(STORAGE_KEY, JSON.stringify(watchlist));
  } catch {
    // ignore storage errors
  }
}

function updateWatchlistBar() {
  const { count, total_mins } = getWatchlistSummary(watchlist);
  if (countEl) countEl.textContent = String(count);
  if (minsEl) minsEl.textContent = String(total_mins);
}

function renderTabs() {
  if (!tabsEl) return;
  tabsEl.replaceChildren(
    ...CATEGORIES.map((cat) => {
      const btn = document.createElement("button");
      btn.type = "button";
      btn.textContent = cat;
      btn.setAttribute("role", "tab");
      btn.setAttribute("aria-selected", String(cat === currentCategory));
      btn.onclick = () => {
        currentCategory = cat;
        renderTabs();
        renderVideos();
      };
      return btn;
    })
  );
}

function renderVideos() {
  if (!gridEl) return;
  const videos = getVideos(currentCategory, currentQuery);
  if (videos.length === 0) {
    const empty = document.createElement("p");
    empty.className = "section-sub";
    empty.textContent = "No matching streams or animations found. Try clearing your search!";
    gridEl.replaceChildren(empty);
    return;
  }

  gridEl.replaceChildren(
    ...videos.map((v) => {
      const card = document.createElement("article");
      card.className = "video-card";

      const thumbWrap = document.createElement("a");
      thumbWrap.className = "thumb-wrap";
      thumbWrap.href = `https://www.youtube.com/watch?v=${v.video_id}`;
      thumbWrap.target = "_blank";
      thumbWrap.rel = "noopener noreferrer";

      const img = document.createElement("img");
      img.src = `https://i.ytimg.com/vi/${v.video_id}/hqdefault.jpg`;
      img.alt = v.title;
      img.loading = "lazy";

      const dur = document.createElement("span");
      dur.className = "duration-tag";
      dur.textContent = `${v.duration_mins}m VOD`;
      thumbWrap.append(img, dur);

      const body = document.createElement("div");
      body.className = "video-body";

      const cat = document.createElement("span");
      cat.className = "video-cat";
      cat.textContent = `${v.category} · ${v.published}`;

      const title = document.createElement("h3");
      title.className = "video-title";
      title.textContent = v.title;

      const summary = document.createElement("p");
      summary.className = "video-summary";
      summary.textContent = v.summary;

      const actions = document.createElement("div");
      actions.className = "video-actions";

      const link = document.createElement("a");
      link.className = "watch-link";
      link.href = `https://www.youtube.com/watch?v=${v.video_id}`;
      link.target = "_blank";
      link.rel = "noopener noreferrer";
      link.textContent = "Watch on YouTube →";

      const pickBtn = document.createElement("button");
      pickBtn.type = "button";
      const inList = watchlist.includes(v.id);
      pickBtn.className = `pick-btn${inList ? " picked" : ""}`;
      pickBtn.textContent = inList ? "In Queue ✓" : "+ Queue";
      pickBtn.onclick = () => {
        if (watchlist.includes(v.id)) {
          watchlist = watchlist.filter((id) => id !== v.id);
        } else {
          watchlist = [...watchlist, v.id];
        }
        saveWatchlist();
        updateWatchlistBar();
        renderVideos();
      };

      actions.append(link, pickBtn);
      body.append(cat, title, summary, actions);
      card.append(thumbWrap, body);
      return card;
    })
  );
}

if (searchEl) {
  searchEl.addEventListener("input", (e) => {
    currentQuery = e.target.value;
    renderVideos();
  });
}

if (clearBtn) {
  clearBtn.onclick = () => {
    watchlist = [];
    saveWatchlist();
    updateWatchlistBar();
    renderVideos();
  };
}

if (rollBtn && promptEl) {
  promptEl.textContent = getPrompt(promptSeed);
  rollBtn.onclick = () => {
    promptSeed += 1;
    promptEl.textContent = getPrompt(promptSeed);
  };
}

renderTabs();
renderVideos();
updateWatchlistBar();
