/**
 * Tests of the player of syllable clips, with a fake audio element and fake timers: the order of the clips, the pauses, one
 * clip at a time, a new sequence that stops the old one, a syllable without a clip, a clip that fails, and the stop.
 */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { SyllablePlayer } from "./audio-player";
import { MISSING_PAUSE_MS, SYLLABLE_PAUSE_MS, type PlayItem, type Sequence } from "./syllables";

/** An audio element that does nothing but remember. `finish` and `fail` stand for the browser saying that the clip ended or failed. */
class FakeAudio {
  static made: FakeAudio[] = [];
  static started: string[] = [];
  src = "";
  preload = "";
  error: unknown = null;
  onended: (() => void) | null = null;
  onerror: (() => void) | null = null;
  paused = 0;
  constructor() {
    FakeAudio.made.push(this);
  }
  play(): Promise<void> {
    FakeAudio.started.push(this.src);
    return Promise.resolve();
  }
  pause(): void {
    this.paused += 1;
  }
  finish(): void {
    this.onended?.();
  }
  fail(): void {
    this.error = "network";
    this.onerror?.();
  }
}

const item = (key: string | null, group: string, index: number, pauseAfter: number): PlayItem => ({
  key,
  text: key ?? "x",
  roman: key,
  reason: key ? "ok" : "no_clip",
  group,
  index,
  pauseAfter,
});
const sequence = (id: string, items: PlayItem[]): Sequence => ({ id, items, missing: items.filter((i) => i.key === null) });
const clips = () => FakeAudio.started.map((url) => url.split("/").pop());

let player: SyllablePlayer;
beforeEach(() => {
  vi.useFakeTimers();
  FakeAudio.made = [];
  FakeAudio.started = [];
  vi.stubGlobal("Audio", FakeAudio);
  vi.spyOn(console, "warn").mockImplementation(() => undefined);
  vi.spyOn(console, "error").mockImplementation(() => undefined);
  player = new SyllablePlayer();
});
afterEach(() => {
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("a sequence", () => {
  it("plays ma and then nre, each clip after the end of the one before and after the pause", () => {
    player.play(sequence("w", [item("ma_a", "g", 0, SYLLABLE_PAUSE_MS), item("nra_e", "g", 1, 0)]));
    expect(clips()).toEqual(["ma_a"]);
    expect(player.getState()).toMatchObject({ sequenceId: "w", status: "playing", item: { key: "ma_a", index: 0 } });
    // the second clip does not start before the first has ended, and not before the pause
    vi.advanceTimersByTime(5000);
    expect(clips()).toEqual(["ma_a"]);
    FakeAudio.made[0].finish();
    vi.advanceTimersByTime(SYLLABLE_PAUSE_MS - 1);
    expect(clips()).toEqual(["ma_a"]);
    vi.advanceTimersByTime(1);
    expect(clips()).toEqual(["ma_a", "nra_e"]);
    expect(player.getState().item).toMatchObject({ key: "nra_e", index: 1 });
    FakeAudio.made[0].finish();
    vi.advanceTimersByTime(10);
    expect(player.getState()).toMatchObject({ status: "idle", item: null });
  });

  it("uses one audio element for everything, so that one clip sounds at a time", () => {
    player.play(sequence("a", [item("ka_a", "g", 0, 0)]));
    player.play(sequence("b", [item("ga_a", "g", 0, 0)]));
    expect(FakeAudio.made).toHaveLength(1);
  });

  it("loads a clip only when its turn comes", () => {
    player.play(sequence("w", [item("ka_a", "g", 0, 10), item("ga_a", "g", 1, 10), item("pa_a", "g", 2, 0)]));
    expect(clips()).toEqual(["ka_a"]);
    FakeAudio.made[0].finish();
    vi.advanceTimersByTime(10);
    expect(clips()).toEqual(["ka_a", "ga_a"]);
    expect(clips()).not.toContain("pa_a");
  });

  it("asks for the clip under /api/letters/audio and nowhere else", () => {
    player.play(sequence("w", [item("ka_ae", "g", 0, 0)]));
    expect(FakeAudio.started).toEqual(["/api/letters/audio/ka_ae"]);
  });
});

describe("a new sequence and the stop", () => {
  it("a new sequence stops the one that plays, and the old one does not go on", () => {
    player.play(sequence("a", [item("ka_a", "g", 0, 50), item("ga_a", "g", 1, 0)]));
    const audio = FakeAudio.made[0];
    player.play(sequence("b", [item("pa_a", "h", 0, 0)]));
    expect(audio.paused).toBeGreaterThanOrEqual(1);
    expect(player.getState().sequenceId).toBe("b");
    // the end of the first clip, arriving late, must not start the second clip of the old sequence
    audio.finish();
    vi.advanceTimersByTime(1000);
    expect(clips()).toEqual(["ka_a", "pa_a"]);
  });

  it("the stop ends the pause that runs, pauses the clip and leaves nothing to start", () => {
    player.play(sequence("a", [item("ka_a", "g", 0, 50), item("ga_a", "g", 1, 0)]));
    FakeAudio.made[0].finish();
    player.stop();
    vi.advanceTimersByTime(1000);
    expect(clips()).toEqual(["ka_a"]);
    expect(FakeAudio.made[0].paused).toBeGreaterThanOrEqual(1);
    expect(player.getState()).toMatchObject({ status: "idle", item: null });
  });

  it("a press on the same sequence again starts it again from the first clip", () => {
    const again = sequence("a", [item("ka_a", "g", 0, 0)]);
    player.play(again);
    player.play(again);
    expect(clips()).toEqual(["ka_a", "ka_a"]);
  });
});

describe("a syllable without a clip", () => {
  it("is skipped with the pause of a missing clip, reported, and the sequence goes on", () => {
    player.play(sequence("w", [item("ma_a", "g", 0, 10), item(null, "g", 1, MISSING_PAUSE_MS), item("nra_e", "g", 2, 0)]));
    FakeAudio.made[0].finish();
    vi.advanceTimersByTime(10);
    // the missing syllable is the one that is current, and it is reported from the start
    expect(player.getState().item).toMatchObject({ key: null, index: 1 });
    expect(player.getState().missing.map((m) => m.index)).toEqual([1]);
    expect(clips()).toEqual(["ma_a"]);
    vi.advanceTimersByTime(MISSING_PAUSE_MS - 1);
    expect(clips()).toEqual(["ma_a"]);
    vi.advanceTimersByTime(1);
    expect(clips()).toEqual(["ma_a", "nra_e"]);
    expect(console.warn).toHaveBeenCalled();
  });

  it("keeps the report after the sequence has ended, until the next one starts", () => {
    player.play(sequence("w", [item(null, "g", 0, 5)]));
    vi.advanceTimersByTime(5);
    expect(player.getState()).toMatchObject({ status: "idle" });
    expect(player.getState().missing).toHaveLength(1);
    player.play(sequence("x", [item("ka_a", "h", 0, 0)]));
    expect(player.getState().missing).toEqual([]);
  });
});

describe("a clip that cannot be played", () => {
  it("is logged and reported, and the sequence goes on after a pause", () => {
    player.play(sequence("w", [item("ka_a", "g", 0, 10), item("ga_a", "g", 1, 0)]));
    FakeAudio.made[0].fail();
    expect(player.getState().failed).toMatchObject({ key: "ka_a" });
    expect(console.error).toHaveBeenCalled();
    vi.advanceTimersByTime(MISSING_PAUSE_MS);
    expect(clips()).toEqual(["ka_a", "ga_a"]);
  });

  it("is also reported when the browser refuses to play it", async () => {
    vi.spyOn(FakeAudio.prototype, "play").mockRejectedValueOnce(new DOMException("blocked", "NotAllowedError"));
    player.play(sequence("w", [item("ka_a", "g", 0, 0)]));
    await vi.advanceTimersByTimeAsync(0);
    expect(player.getState().failed).toMatchObject({ key: "ka_a" });
  });

  it("does not call an interrupted clip a failure", async () => {
    vi.spyOn(FakeAudio.prototype, "play").mockRejectedValueOnce(new DOMException("interrupted", "AbortError"));
    player.play(sequence("w", [item("ka_a", "g", 0, 0)]));
    await vi.advanceTimersByTimeAsync(0);
    expect(player.getState().failed).toBeNull();
  });

  it("forgets an old failure when a new sequence starts", () => {
    player.play(sequence("w", [item("ka_a", "g", 0, 0)]));
    FakeAudio.made[0].fail();
    player.play(sequence("x", [item("ga_a", "g", 0, 0)]));
    expect(player.getState().failed).toBeNull();
  });
});

describe("what a page may do", () => {
  it("tells its listeners about every change, and a listener that left hears nothing more", () => {
    const seen: string[] = [];
    const off = player.subscribe(() => seen.push(String(player.getState().item?.key)));
    player.play(sequence("w", [item("ka_a", "g", 0, 0)]));
    expect(seen.length).toBeGreaterThan(0);
    off();
    const before = seen.length;
    player.stop();
    expect(seen).toHaveLength(before);
  });

  it("never plays before it is asked: a player that is made, and a state that is read, make no sound", () => {
    player.getState();
    player.subscribe(() => undefined);
    expect(FakeAudio.made).toHaveLength(0);
    expect(FakeAudio.started).toEqual([]);
  });
});
