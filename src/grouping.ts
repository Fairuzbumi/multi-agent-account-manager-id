// Pengelompokan akun di sidebar.
//
// Data pengelompokan hanya disimpan di localStorage perangkat ini dan tidak
// menyentuh backend, kredensial login, cookie, maupun sinkronisasi WebDAV.
// Kunci akun memakai format "providerId:uuid" agar stabil antar-render.

export const ACCOUNT_GROUPING_STORAGE_KEY = "maam.accountGrouping.v1";
export const UNGROUPED_SECTION_ID = "__ungrouped__";

export interface AccountGroup {
  id: string;
  name: string;
}

export interface AccountGroupingState {
  groups: AccountGroup[];
  /** Peta kunci akun ("providerId:uuid") ke id grup. */
  assignments: Record<string, string>;
  /** Status ciut per id grup (termasuk UNGROUPED_SECTION_ID). */
  collapsed: Record<string, boolean>;
}

export function emptyAccountGrouping(): AccountGroupingState {
  return { groups: [], assignments: {}, collapsed: {} };
}

export function accountGroupingKey(providerId: string, uuid: string): string {
  return `${providerId}:${uuid}`;
}

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

export function loadAccountGrouping(): AccountGroupingState {
  try {
    const raw = localStorage.getItem(ACCOUNT_GROUPING_STORAGE_KEY);
    if (!raw) return emptyAccountGrouping();
    const parsed: unknown = JSON.parse(raw);
    if (!isRecord(parsed)) return emptyAccountGrouping();

    const groups: AccountGroup[] = [];
    const seenIds = new Set<string>();
    if (Array.isArray(parsed.groups)) {
      for (const item of parsed.groups) {
        if (!isRecord(item)) continue;
        const id = typeof item.id === "string" ? item.id.trim() : "";
        const name = typeof item.name === "string" ? item.name.trim() : "";
        if (!id || !name || id === UNGROUPED_SECTION_ID || seenIds.has(id)) continue;
        seenIds.add(id);
        groups.push({ id, name });
      }
    }

    const assignments: Record<string, string> = {};
    if (isRecord(parsed.assignments)) {
      for (const [key, value] of Object.entries(parsed.assignments)) {
        if (typeof value === "string" && seenIds.has(value)) {
          assignments[key] = value;
        }
      }
    }

    const collapsed: Record<string, boolean> = {};
    if (isRecord(parsed.collapsed)) {
      for (const [key, value] of Object.entries(parsed.collapsed)) {
        if (value === true && (key === UNGROUPED_SECTION_ID || seenIds.has(key))) {
          collapsed[key] = true;
        }
      }
    }

    return { groups, assignments, collapsed };
  } catch {
    return emptyAccountGrouping();
  }
}

export function saveAccountGrouping(state: AccountGroupingState): void {
  try {
    localStorage.setItem(ACCOUNT_GROUPING_STORAGE_KEY, JSON.stringify(state));
  } catch {
    // Abaikan kegagalan penyimpanan (mis. kuota localStorage penuh).
  }
}

/** Id grup akun, atau null bila akun belum dikelompokkan / grupnya sudah tidak ada. */
export function groupIdForAccount(
  state: AccountGroupingState,
  providerId: string,
  uuid: string
): string | null {
  const groupId = state.assignments[accountGroupingKey(providerId, uuid)];
  if (!groupId) return null;
  return state.groups.some((g) => g.id === groupId) ? groupId : null;
}

function normalizeGroupName(name: string): string {
  return name.trim().replace(/\s+/g, " ");
}

function groupNameTaken(
  state: AccountGroupingState,
  name: string,
  exceptGroupId?: string
): boolean {
  const lower = name.toLowerCase();
  return state.groups.some(
    (g) => g.id !== exceptGroupId && g.name.toLowerCase() === lower
  );
}

function newGroupId(): string {
  try {
    return crypto.randomUUID();
  } catch {
    return `grup-${Date.now().toString(36)}-${Math.random().toString(36).slice(2, 10)}`;
  }
}

export type GroupNameResult =
  | { ok: true; group: AccountGroup }
  | { ok: false; error: string };

/** Buat grup baru di urutan paling bawah. Nama kosong/duplikat ditolak. */
export function createAccountGroup(
  state: AccountGroupingState,
  rawName: string
): GroupNameResult {
  const name = normalizeGroupName(rawName);
  if (!name) return { ok: false, error: "Nama grup tidak boleh kosong." };
  if (groupNameTaken(state, name)) {
    return { ok: false, error: "Nama grup sudah dipakai. Pilih nama lain." };
  }
  const group: AccountGroup = { id: newGroupId(), name };
  state.groups.push(group);
  return { ok: true, group };
}

export function renameAccountGroup(
  state: AccountGroupingState,
  groupId: string,
  rawName: string
): GroupNameResult {
  const group = state.groups.find((g) => g.id === groupId);
  if (!group) return { ok: false, error: "Grup tidak ditemukan." };
  const name = normalizeGroupName(rawName);
  if (!name) return { ok: false, error: "Nama grup tidak boleh kosong." };
  if (groupNameTaken(state, name, groupId)) {
    return { ok: false, error: "Nama grup sudah dipakai. Pilih nama lain." };
  }
  group.name = name;
  return { ok: true, group };
}

/**
 * Hapus grup. Akun di dalamnya TIDAK dihapus; penugasannya dilepas sehingga
 * kembali ke section "Belum dikelompokkan".
 */
export function deleteAccountGroup(state: AccountGroupingState, groupId: string): void {
  state.groups = state.groups.filter((g) => g.id !== groupId);
  for (const [key, value] of Object.entries(state.assignments)) {
    if (value === groupId) delete state.assignments[key];
  }
  delete state.collapsed[groupId];
}

/** Geser urutan grup. Mengembalikan false bila sudah di ujung. */
export function moveAccountGroup(
  state: AccountGroupingState,
  groupId: string,
  direction: -1 | 1
): boolean {
  const index = state.groups.findIndex((g) => g.id === groupId);
  const target = index + direction;
  if (index < 0 || target < 0 || target >= state.groups.length) return false;
  const [group] = state.groups.splice(index, 1);
  state.groups.splice(target, 0, group);
  return true;
}

/** Pindahkan akun ke grup, atau lepas dari grup bila groupId null. */
export function assignAccountToGroup(
  state: AccountGroupingState,
  providerId: string,
  uuid: string,
  groupId: string | null
): void {
  const key = accountGroupingKey(providerId, uuid);
  if (groupId && state.groups.some((g) => g.id === groupId)) {
    state.assignments[key] = groupId;
  } else {
    delete state.assignments[key];
  }
}

export function isSectionCollapsed(
  state: AccountGroupingState,
  sectionId: string
): boolean {
  return state.collapsed[sectionId] === true;
}

export function toggleSectionCollapsed(
  state: AccountGroupingState,
  sectionId: string
): void {
  if (state.collapsed[sectionId]) {
    delete state.collapsed[sectionId];
  } else {
    state.collapsed[sectionId] = true;
  }
}
