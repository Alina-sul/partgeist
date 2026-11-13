// Typed wrappers over Tauri commands. One function per Rust command in
// apps/desktop/src-tauri/src/commands/*. Keep names identical to the Rust side.
import { invoke } from "@tauri-apps/api/core";
import { convertFileSrc } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import type {
  AnalysisDecision,
  Build,
  BuildItem,
  BuildStatus,
  ExportFormat,
  JobDelta,
  Category,
  ChatMessage,
  Crumb,
  Item,
  ItemDraft,
  ItemSummary,
  Job,
  Note,
  NoteSource,
  Settings,
  UsageTotals,
} from "./types";

export interface BuildUsage {
  build: Build;
  quantity: number;
}

// --- categories & browsing -------------------------------------------------------------
export const listCategories = () => invoke<Category[]>("list_categories");
export const categoryTrail = (id: string) => invoke<Crumb[]>("category_trail", { id });
export const createCategory = (parentId: string | null, name: string) =>
  invoke<Category>("create_category", { parentId, name });
export const renameCategory = (id: string, name: string) =>
  invoke<void>("rename_category", { id, name });
export const deleteCategory = (id: string) => invoke<void>("delete_category", { id });
export const listItemsInCategory = (id: string) =>
  invoke<ItemSummary[]>("list_items_in_category", { id });
export const recentItems = (limit = 12) => invoke<ItemSummary[]>("recent_items", { limit });
export const searchItems = (query: string) => invoke<ItemSummary[]>("search_items", { query });

// --- items -------------------------------------------------------------------------------
export const getItem = (id: string) => invoke<Item>("get_item", { id });
export const updateItem = (id: string, draft: ItemDraft) =>
  invoke<Item>("update_item", { id, draft });
export const adjustCount = (id: string, delta: number) =>
  invoke<Item>("adjust_count", { id, delta });
export const deleteItem = (id: string) => invoke<void>("delete_item", { id });
export const buildsUsingItem = (itemId: string) =>
  invoke<BuildUsage[]>("builds_using_item", { itemId });
// --- notes -------------------------------------------------------------------------------
export const listNotes = (itemId: string) => invoke<Note[]>("list_notes", { itemId });
export const addNote = (itemId: string, body: string, source: NoteSource = "user") =>
  invoke<Note>("add_note", { itemId, body, source });
export const updateNote = (id: string, body: string) => invoke<void>("update_note", { id, body });
export const deleteNote = (id: string) => invoke<void>("delete_note", { id });

// --- chat & deep dive (asynchronous: returns a Job, result arrives via onJob) ------------
export const listChat = (itemId: string) => invoke<ChatMessage[]>("list_chat", { itemId });
export const sendChat = (itemId: string, text: string) =>
  invoke<Job>("send_chat", { itemId, text });
export const clearChat = (itemId: string) => invoke<void>("clear_chat", { itemId });
export const requestDeepDive = (itemId: string) => invoke<Job>("request_deep_dive", { itemId });
/** "What do I have that can…" over the whole catalogue; result is JobOutput.ask. */
export const askCatalogue = (question: string) => invoke<Job>("ask_catalogue", { question });

// --- photos & identification ---------------------------------------------------------------
/** Stages a downscaled copy for identification; the photo itself is never kept. */
export const importPhoto = (path: string) => invoke<string>("import_photo", { path });
/** One identification for one part from one or more staged photos. */
export const startAnalysis = (photoPaths: string[]) =>
  invoke<Job>("start_analysis", { photoPaths });
export const discardPhoto = (path: string) => invoke<void>("discard_photo", { path });
/** Identify again with the owner's note on what the previous answer got wrong. */
export const reidentify = (jobId: string, note: string) =>
  invoke<Job>("reidentify", { jobId, note });
/** Ask Claude to (re)draw the item's SVG blueprint. */
export const requestSketch = (itemId: string) => invoke<Job>("request_sketch", { itemId });
/** Translate the item into the current UI language; null when there is nothing to do. */
export const requestTranslation = (itemId: string) =>
  invoke<Job | null>("request_translation", { itemId });
/** After a language switch: queue a translation for every item that lacks one. */
export const requestMissingTranslations = () => invoke<Job[]>("request_missing_translations");
/** Rewrite the item's source text in the beginner style; null while one is already running. */
export const requestRewrite = (itemId: string) => invoke<Job | null>("request_rewrite", { itemId });
export const resolveAnalysis = (jobId: string, decision: AnalysisDecision) =>
  invoke<Item | null>("resolve_analysis", { jobId, decision });
export const categoryForPath = (path: string[], pathHe: string[]) =>
  invoke<Category>("category_for_path", { path, pathHe });

// --- builds --------------------------------------------------------------------------------
export const listBuilds = () => invoke<Build[]>("list_builds");
export const getBuild = (id: string) => invoke<Build>("get_build", { id });
export const createBuild = (name: string, description = "") =>
  invoke<Build>("create_build", { name, description });
export const updateBuild = (id: string, name: string, description: string) =>
  invoke<Build>("update_build", { id, name, description });
export const deleteBuild = (id: string) => invoke<void>("delete_build", { id });
export const listBuildItems = (buildId: string) =>
  invoke<BuildItem[]>("list_build_items", { buildId });
export const setBuildItem = (buildId: string, itemId: string, quantity: number) =>
  invoke<void>("set_build_item", { buildId, itemId, quantity });
/** "built" takes the parts out of stock; "planned" puts them back. */
export const setBuildStatus = (id: string, status: BuildStatus) =>
  invoke<Build>("set_build_status", { id, status });

// --- jobs, usage, settings -----------------------------------------------------------------
export const getJob = (id: string) => invoke<Job>("get_job", { id });
export const recentJobs = (limit = 20) => invoke<Job[]>("recent_jobs", { limit });
export const retryJob = (id: string) => invoke<Job>("retry_job", { id });
export const cancelJob = (id: string) => invoke<Job>("cancel_job", { id });
export const usageTotals = () => invoke<UsageTotals>("usage_totals");
export const getSettings = () => invoke<Settings>("get_settings");
export const saveSettings = (settings: Settings) => invoke<Settings>("save_settings", { settings });
export const dataDir = () => invoke<string>("data_dir");
export const exportCatalogue = (format: ExportFormat, path: string) =>
  invoke<void>("export_catalogue", { format, path });

/** Fires on every job status change (queued → running → done | failed). */
export const onJob = (handler: (job: Job) => void): Promise<UnlistenFn> =>
  listen<Job>("job-updated", (e) => handler(e.payload));

/** Fires repeatedly while a chat reply streams; `text` is the whole reply so far. */
export const onJobDelta = (handler: (delta: JobDelta) => void): Promise<UnlistenFn> =>
  listen<JobDelta>("job-delta", (e) => handler(e.payload));

/** Turns an absolute path (blueprint, staged photo) into a URL the webview may load. */
export const fileUrl = (absolutePath: string) => convertFileSrc(absolutePath);
