use super::celebi_rng::{shiny, Candidate, Position, Search, Snapshot, Track};

pub const SEARCH_COUNT: u32 = 131_072;
pub const SEARCH_BATCH: u32 = 4096;
const MAX_AUTO_RESEARCHES: u8 = 32;
// Retained only for the legacy diagnostic screen text. Runtime authorization
// uses `supported_cpu_mhz` below.
pub const EXPECTED_CPU_MHZ: u32 = 268;
// Encounter targets (map group, number); player tile (x, y), facing up.
// Celebi: Ilex Forest shrine, Lv30, GS Ball dialog then A.
// Suicune: Ecruteak City below the Tin Tower door; stepping in (Tin Tower 1F,
//   3:4) runs TinTower1FSuicuneBattleScript: Lv40, no text box, no input.
// Ho-Oh: Tin Tower roof (15:12); Lugia: Whirl Islands chamber (3:73). Both
//   stand at (9,5); the player talks from (9,6) facing up. The script prints
//   one cry text with no waitbutton and starts a Lv60 battle: one A press.
#[cfg(not(any(
    feature = "suicune",
    feature = "hooh",
    feature = "lugia",
    feature = "beasts",
    feature = "snorlax",
    feature = "prize"
)))]
mod target {
    pub const START_MAP: (u8, u8) = (3, 52);
    pub const START_XY: (u8, u8) = (8, 23);
    pub const TARGET_SPECIES: u8 = 251;
    pub const TARGET_LEVEL: u8 = 30;
    pub const TARGET_NAME: &str = "CELEBI";
}
#[cfg(feature = "suicune")]
mod target {
    pub const START_MAP: (u8, u8) = (4, 9);
    pub const START_XY: (u8, u8) = (37, 8);
    pub const TARGET_SPECIES: u8 = 245;
    pub const TARGET_LEVEL: u8 = 40;
    pub const TARGET_NAME: &str = "SUICUNE";
    pub const ENCOUNTER_MAP: (u8, u8) = (3, 4);
}
#[cfg(feature = "hooh")]
mod target {
    pub const START_MAP: (u8, u8) = (15, 12);
    pub const START_XY: (u8, u8) = (9, 6);
    pub const TARGET_SPECIES: u8 = 250;
    pub const TARGET_LEVEL: u8 = 60;
    pub const TARGET_NAME: &str = "HO-OH";
}
#[cfg(feature = "lugia")]
mod target {
    pub const START_MAP: (u8, u8) = (3, 73);
    pub const START_XY: (u8, u8) = (9, 6);
    pub const TARGET_SPECIES: u8 = 249;
    pub const TARGET_LEVEL: u8 = 60;
    pub const TARGET_NAME: &str = "LUGIA";
}
// Raikou / Entei (roaming, Lv40). Spot from gsclua's
// gsc_wild_legendary_beasts.lua (Route 38 grass next to Ecruteak); console
// method: save inside the gate at its Route 38 exit. Continue scatters each
// beast over the 16 roaming routes and records the gate as the last map, so
// the single step onto Route 38 lets a beast on Route 37/39/42 move in
// (UpdateRoamMons never moves a beast onto the map you just left, which is
// why plain in/out door crossing can never bring one to Route 38). If none
// arrives, soft reset and reload. DVs are rolled at the first encounter.
#[cfg(feature = "beasts")]
mod target {
    pub const START_MAP: (u8, u8) = (1, 12); // Route 38
    pub const GATE_MAP: (u8, u8) = (1, 9); // Route 38 Ecruteak gate
    pub const START_XY: (u8, u8) = (35, 8); // door tile into the gate
    pub const TARGET_SPECIES: u8 = 243;
    pub const TARGET_LEVEL: u8 = 40;
    pub const TARGET_NAME: &str = "BEAST";
}
// Snorlax: Vermilion City, sprite at (34,8). VermilionSnorlax only wakes it
// if wMapMusic is the Poke Flute channel and the player stands next to it
// (SnorlaxAwake). The radio is not kept across a reload, so each attempt
// tunes the Pokegear radio to 20.0 (knob 78) first; closing the Pokegear
// leaves the station playing. Then one A press: cry text without
// waitbutton, Lv50 battle.
#[cfg(feature = "snorlax")]
mod target {
    pub const START_MAP: (u8, u8) = (12, 3); // Vermilion City
    pub const START_XY: (u8, u8) = (34, 10); // below Snorlax, facing up
    pub const TARGET_SPECIES: u8 = 143;
    pub const TARGET_LEVEL: u8 = 50;
    pub const TARGET_NAME: &str = "SNORLAX";
}
// Celadon Game Corner prize room (21:20). The Pokemon counter is the bg event
// at (4,1); the player stands at (4,2) facing up. PokemonVendor: intro text,
// menu (PIKACHU, PORYGON, LARVITAR, CANCEL), yes/no, "Here you go!", a
// Pokedex entry if the species isn't caught, then givepoke: the party slot
// (DVs from Random, then stats) is written before the nickname question, and
// takecoins runs only after it.
#[cfg(feature = "prize")]
mod prize_room {
    pub const START_MAP: (u8, u8) = (21, 20);
    pub const START_XY: (u8, u8) = (4, 2);
}
#[cfg(feature = "prizepikachu")]
mod target {
    pub use super::prize_room::*;
    pub const TARGET_SPECIES: u8 = 25;
    pub const TARGET_LEVEL: u8 = 25;
    pub const TARGET_NAME: &str = "PIKACHU";
    pub const PRIZE_PRICE: u16 = 2222;
    pub const PRIZE_MENU_ROW: u8 = 1;
    /// hp, atk, def, spd, sat, sdf (data/pokemon/base_stats/pikachu.asm)
    pub const BASE_STATS: [u8; 6] = [35, 55, 30, 90, 50, 40];
    /// Medium Fast: 25^3.
    pub const LEVEL_EXP: u32 = 15_625;
}
#[cfg(feature = "prizelarvitar")]
mod target {
    pub use super::prize_room::*;
    pub const TARGET_SPECIES: u8 = 246;
    pub const TARGET_LEVEL: u8 = 40;
    pub const TARGET_NAME: &str = "LARVITAR";
    pub const PRIZE_PRICE: u16 = 8888;
    pub const PRIZE_MENU_ROW: u8 = 3;
    /// hp, atk, def, spd, sat, sdf (data/pokemon/base_stats/larvitar.asm)
    pub const BASE_STATS: [u8; 6] = [50, 64, 50, 41, 45, 50];
    /// Slow: 5 * 40^3 / 4.
    pub const LEVEL_EXP: u32 = 80_000;
}
pub use target::*;

pub const fn is_target_species(species: u8) -> bool {
    if cfg!(feature = "beasts") {
        species == 243 || species == 244
    } else {
        species == TARGET_SPECIES
    }
}

pub const fn supported_cpu_mhz(cpu_mhz: u32) -> bool {
    cpu_mhz == 268 || cpu_mhz == 804
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Idle,
    Searching,
    Candidate,
    Stepping,
    PreTarget,
    Ready,
    Waiting,
    Shiny,
    Miss,
    Fault,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    None,
    Search,
    Arm,
    Cancel,
    Trigger,
    Resume,
}

#[derive(Clone, Copy, Debug)]
pub struct Observation {
    pub rng: Option<Snapshot>,
    pub cpu_mhz: u32,
    pub tid: u16,
    pub map: (u8, u8),
    pub battle: u8,
    pub battle_start: u8,
    pub battle_ended: u8,
    pub species: u8,
    pub level: u8,
    pub hp: u16,
    pub max_hp: u16,
    pub dvs: [u8; 2],
}

impl Observation {
    fn environment_error(&self) -> Option<&'static str> {
        if self.cpu_mhz == 0 {
            Some("CPU query unavailable")
        } else if !supported_cpu_mhz(self.cpu_mhz) {
            Some("CPU mismatch; see values")
        } else if self.map != START_MAP {
            Some("Map mismatch; see values")
        } else {
            None
        }
    }
    fn environment_ok(&self) -> bool {
        self.environment_error().is_none()
    }
    fn encounter_ready(&self) -> bool {
        self.battle == 1
            && is_target_species(self.species)
            && self.level == TARGET_LEVEL
            && self.hp > 0
            && self.hp <= self.max_hp
            && self.battle_ended == 0
    }
}

pub struct Session {
    pub phase: Phase,
    pub message: &'static str,
    pub candidate: Option<Candidate>,
    pub result: Option<[u8; 2]>,
    pub anchor: Option<Snapshot>,
    search: Option<Search>,
    track: Option<Track>,
    wait_frames: u32,
    saw_pre_battle: bool,
    saw_battle_init: bool,
    stable_frames: u8,
    last_dvs: Option<[u8; 2]>,
    last_step_advance: Option<u32>,
    waiting_last_advance: u32,
    stalled: u16,
    auto_researches: u8,
    required_outcome_mask: u64,
    tail64_model1: bool,
}

impl Session {
    pub fn invalidate_battle_sample(&mut self) {
        self.stable_frames = 0;
        self.last_dvs = None;
    }
    pub const fn new() -> Self {
        Self {
            phase: Phase::Idle,
            message: "Pause at GS BALL text",
            candidate: None,
            result: None,
            anchor: None,
            search: None,
            track: None,
            wait_frames: 0,
            saw_pre_battle: false,
            saw_battle_init: false,
            stable_frames: 0,
            last_dvs: None,
            last_step_advance: None,
            waiting_last_advance: 0,
            stalled: 0,
            auto_researches: 0,
            required_outcome_mask: u64::MAX,
            tail64_model1: false,
        }
    }

    pub fn set_required_outcome_mask(&mut self, mask: u64) {
        self.required_outcome_mask = if mask == 0 { u64::MAX } else { mask };
    }

    pub fn enable_tail64_model1(&mut self) {
        self.tail64_model1 = true;
    }

    /// Begin the encounter only from the exact target displayed by the public
    /// Celebi generator. The automatic JOYP path arms one VBlank earlier;
    /// physical-A reference mode deliberately advances to Candidate.snapshot.
    pub fn trigger_public_target(&mut self, obs: Observation) -> bool {
        let expected = self.candidate.map(|candidate| candidate.snapshot);
        if self.phase != Phase::Ready || expected.is_none() || obs.rng != expected {
            self.fail("Physical A was not at public target");
            return false;
        }
        let snap = expected.unwrap();
        self.phase = Phase::Waiting;
        self.waiting_last_advance = snap.advance;
        self.saw_pre_battle = obs.battle == 0;
        self.message = "Wait; no more inputs";
        true
    }

    /// Start the encounter from the frozen GS Ball boundary after the nearest
    /// public candidate has supplied the desired shiny DV pair.  The direct
    /// resolver controls the three later item/DV outputs, so reaching the
    /// candidate's natural Advance is deliberately unnecessary in fast mode.
    pub fn trigger_selected_candidate_now(&mut self, obs: Observation) -> bool {
        let anchor = self.anchor;
        if self.phase != Phase::Candidate
            || self.candidate.is_none()
            || anchor.is_none()
            || obs.rng != anchor
        {
            self.fail("Fast A was not at frozen anchor");
            return false;
        }
        if let Some(message) = obs.environment_error() {
            self.fail(message);
            return false;
        }
        if obs.battle != 0 {
            self.fail("Battle active before fast A");
            return false;
        }
        let snap = anchor.unwrap();
        self.phase = Phase::Waiting;
        self.waiting_last_advance = snap.advance;
        self.saw_pre_battle = true;
        self.message = "Fast A sent; wait for selected DVs";
        true
    }

    /// Start from the verified GS Ball boundary without selecting or changing
    /// any RNG result. The Reset build uses this after its per-attempt timing
    /// delay; every FF04 read and both DV bytes remain game-generated.
    pub fn trigger_unmodified_now(&mut self, obs: Observation) -> bool {
        if self.phase != Phase::Idle {
            self.fail("Natural trigger was not idle");
            return false;
        }
        if let Some(message) = obs.environment_error() {
            self.fail(message);
            return false;
        }
        if obs.battle != 0 {
            self.fail("Battle active before natural A");
            return false;
        }
        // Reset does not consume, target, or modify the tracked RNG.
        // Keep a valid snapshot for optional audit data when one is already
        // available, but never delay the visible-prompt response waiting for
        // the DIV tracker to identify its phase.
        self.anchor = obs.rng.filter(Snapshot::valid);
        self.phase = Phase::Waiting;
        self.waiting_last_advance = self.anchor.map(|snap| snap.advance).unwrap_or(0);
        self.saw_pre_battle = true;
        self.message = "Natural A sent; game chooses DVs";
        true
    }

    fn search_from(&mut self, snap: Snapshot, message: &'static str) {
        self.anchor = Some(snap);
        self.candidate = None;
        self.track = None;
        self.search = Search::new(snap, SEARCH_COUNT);
        if self.search.is_some() {
            self.phase = Phase::Searching;
            self.message = message;
            self.last_step_advance = None;
            self.stalled = 0;
        } else {
            self.fail("Invalid search range");
        }
    }

    pub fn fail(&mut self, message: &'static str) {
        self.phase = Phase::Fault;
        self.message = message;
        self.search = None;
        self.track = None;
        self.candidate = None;
    }

    pub fn remaining(&self) -> u32 {
        self.search.as_ref().map(Search::remaining).unwrap_or(0)
    }

    // Return true only for ONE upstream-style frame step while remaining paused.
    // No input injection, reset, save edit or automatic encounter confirmation.
    pub fn tick(&mut self, obs: Observation, paused: bool, cmd: Command) -> bool {
        if cmd == Command::Cancel {
            *self = Self::new();
            self.message = "Cancelled; no auto input";
            return false;
        }
        if matches!(self.phase, Phase::Shiny | Phase::Miss) {
            // Latch the result until explicit cancellation. Never reset a shiny.
            return false;
        }
        if cmd == Command::Search && paused {
            let required_outcome_mask = self.required_outcome_mask;
            let tail64_model1 = self.tail64_model1;
            *self = Self::new();
            self.required_outcome_mask = required_outcome_mask;
            self.tail64_model1 = tail64_model1;
            if let Some(message) = obs.environment_error() {
                self.fail(message);
                return false;
            }
            if obs.battle != 0 {
                self.fail("Battle active; see values");
                return false;
            }
            if let Some(snap) = obs.rng.filter(Snapshot::valid) {
                self.search_from(snap, "Searching candidates");
            } else {
                self.fail("Wait for DIV tracking");
            }
        }
        if matches!(self.phase, Phase::Idle | Phase::Fault) {
            return false;
        }
        // Searching uses the frozen HRAM RNG snapshot and in-plugin DIV
        // trackers. D000-DFFF may legitimately expose a graphics WRAM bank at
        // the pause boundary, so do not re-read player/map fields per batch.
        if self.phase == Phase::Searching {
            if !paused || obs.rng != self.anchor || matches!(cmd, Command::Resume | Command::Trigger) {
                self.fail("Snapshot changed");
                return false;
            }
            let search = self.search.as_mut().unwrap();
            let candidate = if self.tail64_model1 {
                search.batch_tail64_model1(SEARCH_BATCH)
            } else {
                search.batch_for_mask(SEARCH_BATCH, self.required_outcome_mask)
            };
            if let Some(candidate) = candidate {
                if candidate.snapshot.advance > self.anchor.unwrap().advance.saturating_add(1) {
                    // Arm one update before the public displayed target.  The
                    // first VC action-button read is observed on the following
                    // tracked update and must therefore equal that target.
                    self.track = Track::new(self.anchor.unwrap(), candidate.auto_trigger_snapshot());
                    self.candidate = Some(candidate);
                    self.phase = Phase::Candidate;
                    self.message = if self.tail64_model1 {
                        "Tail64 model1: arm one before"
                    } else {
                        "Community target: arm one before"
                    };
                }
            } else if search.remaining() == 0 {
                self.fail("No candidate in range");
            }
            return false;
        }
        if self.phase == Phase::Waiting {
            if let Some(snap) = obs.rng {
                if snap.advance < self.waiting_last_advance {
                    self.fail("Reset during encounter");
                    return false;
                }
                self.waiting_last_advance = snap.advance;
            }
            // Do not count pause-loop polls as advancing game frames.
            if !paused {
                self.wait_frames += 1;
                // The exact TID/map fields are banked and may be temporarily
                // unavailable during the encounter transition.  The trigger
                // was already authorized in the verified shrine context, so
                // wait for the specific fresh Celebi battle instead of failing
                // on transient cutscene memory.
                self.saw_pre_battle |= obs.battle == 0;
                if obs.encounter_ready() {
                    // DoBattle sets this flag; BattleTurn clears it after setup.
                    // It is useful when observed, but the bank can switch while
                    // the one-frame value is live.  A verified pre-battle state
                    // followed by stable Celebi fields is an independent fresh
                    // encounter witness.
                    self.saw_battle_init |= obs.battle_start == 1;
                    if self.last_dvs == Some(obs.dvs) {
                        self.stable_frames = self.stable_frames.saturating_add(1);
                    } else {
                        self.stable_frames = 0;
                    }
                    self.last_dvs = Some(obs.dvs);
                    if (self.saw_pre_battle || self.saw_battle_init)
                        && obs.battle_start == 0
                        && self.stable_frames >= 3
                    {
                        self.result = Some(obs.dvs);
                        self.phase = if shiny(obs.dvs[0], obs.dvs[1]) {
                            Phase::Shiny
                        } else {
                            Phase::Miss
                        };
                        self.message = "Actual battle DVs";
                    }
                } else {
                    self.stable_frames = 0;
                    self.last_dvs = None;
                }
                if self.wait_frames > 3600 && self.phase == Phase::Waiting {
                    self.fail("Battle timeout; review");
                }
            }
            return false;
        }
        if !obs.environment_ok() {
            self.fail("Environment changed");
            return false;
        }
        if obs.battle != 0 {
            self.fail("Unexpected battle");
            return false;
        }
        let snap = match obs.rng.filter(Snapshot::valid) {
            Some(s) => s,
            None => {
                self.fail("DIV tracking lost");
                return false;
            }
        };
        if cmd == Command::Resume || (!paused && !matches!(self.phase, Phase::Stepping | Phase::Waiting)) {
            self.fail("Unpaused; search again");
            return false;
        }
        let position = self
            .track
            .as_mut()
            .map(|track| track.observe(snap))
            .unwrap_or(Position::Invalid);
        if position == Position::Invalid {
            // A displayed DIV index can cross one of the upstream model's
            // paired adjustment boundaries differently from a previously
            // anchored prediction.  A stale target must never be used, but
            // this is recoverable: freeze and recompute from the exact live
            // state instead of terminating the whole automatic run.
            self.auto_researches = self.auto_researches.saturating_add(1);
            if self.auto_researches > MAX_AUTO_RESEARCHES {
                self.fail("Repeated RNG shifts; stopped");
            } else {
                self.search_from(snap, "RNG shifted: re-searching");
            }
            return false;
        }
        if cmd == Command::Trigger {
            if position == Position::Target {
                self.phase = Phase::Waiting;
                self.waiting_last_advance = snap.advance;
                self.saw_pre_battle = obs.battle == 0;
                self.message = "Wait; no more inputs";
            } else {
                self.fail("A was not at target");
            }
            return false;
        }
        match position {
            Position::Target => {
                self.phase = Phase::Ready;
                self.message = "At target: manual A";
            }
            Position::PreTarget => {
                self.phase = Phase::PreTarget;
                self.message = "Manual L; verify READY";
            }
            Position::Before => {
                if cmd == Command::Arm && self.phase == Phase::Candidate {
                    self.phase = Phase::Stepping;
                }
                if self.phase == Phase::Stepping {
                    if self.last_step_advance == Some(snap.advance) {
                        self.stalled += 1;
                        if self.stalled > 120 {
                            self.fail("No RNG progress");
                            return false;
                        }
                    } else {
                        self.stalled = 0;
                    }
                    self.last_step_advance = Some(snap.advance);
                    self.message = "Auto step; B cancels";
                    // While paused, request one exact frame step.  While the
                    // game is running, the caller observes every presentation
                    // and pauses at PreTarget/Target instead.
                    return paused;
                }
            }
            Position::Invalid => unreachable!(),
        }
        false
    }
}
