//! Turn structure (rule 500): the phases (500.1) and their steps (501.1,
//! 506.1, 512.1), in order; 505.1 / 505.1a: two main phases, only the first
//! precombat; 505.1b: "first main phase" is this turn's precombat main
//! phase (additional combat phases here add no main phases).
use crate::action::DamageAssignment;
use crate::ids::{ObjectId, PlayerId};
use serde::{Deserialize, Serialize};

#[derive(
    Copy,
    Clone,
    Debug,
    PartialEq,
    Eq,
    Hash,
    Serialize,
    Deserialize,
    schemars::JsonSchema,
    mtg_engine_derive::Walk,
)]
pub enum Step {
    Untap,
    Upkeep,
    Draw,
    PrecombatMain,
    BeginningOfCombat,
    DeclareAttackers,
    DeclareBlockers,
    /// Rule 510.4: only exists if a creature in combat has first or double strike.
    FirstStrikeCombatDamage,
    CombatDamage,
    EndOfCombat,
    PostcombatMain,
    End,
    Cleanup,
}

impl Step {
    pub fn is_main(self) -> bool {
        matches!(self, Step::PrecombatMain | Step::PostcombatMain)
    }

    /// Rules 500.1, 501.1, 506.1, 512.1: whether this step is the first of
    /// its phase (a main phase is a phase of its own, without steps).
    pub fn begins_phase(self) -> bool {
        matches!(
            self,
            Step::Untap
                | Step::PrecombatMain
                | Step::BeginningOfCombat
                | Step::PostcombatMain
                | Step::End
        )
    }

    /// Rule 506.1: whether this step is one of the combat phase's.
    pub fn in_combat(self) -> bool {
        matches!(
            self,
            Step::BeginningOfCombat
                | Step::DeclareAttackers
                | Step::DeclareBlockers
                | Step::FirstStrikeCombatDamage
                | Step::CombatDamage
                | Step::EndOfCombat
        )
    }

    /// The step the turn goes on with once the phase this step is in ends;
    /// `None` in the ending phase (the next turn comes).
    pub fn after_phase(self) -> Option<Step> {
        match self {
            Step::Untap | Step::Upkeep | Step::Draw => Some(Step::PrecombatMain),
            Step::PrecombatMain => Some(Step::BeginningOfCombat),
            Step::BeginningOfCombat
            | Step::DeclareAttackers
            | Step::DeclareBlockers
            | Step::FirstStrikeCombatDamage
            | Step::CombatDamage
            | Step::EndOfCombat => Some(Step::PostcombatMain),
            Step::PostcombatMain => Some(Step::End),
            Step::End | Step::Cleanup => None,
        }
    }

    /// The step that normally follows this one; `None` after cleanup (next
    /// turn). Combat shortcuts (rule 508.8, 510.4) are handled by the engine.
    pub fn next(self) -> Option<Step> {
        Some(match self {
            Step::Untap => Step::Upkeep,
            Step::Upkeep => Step::Draw,
            Step::Draw => Step::PrecombatMain,
            Step::PrecombatMain => Step::BeginningOfCombat,
            Step::BeginningOfCombat => Step::DeclareAttackers,
            Step::DeclareAttackers => Step::DeclareBlockers,
            Step::DeclareBlockers => Step::FirstStrikeCombatDamage,
            Step::FirstStrikeCombatDamage => Step::CombatDamage,
            Step::CombatDamage => Step::EndOfCombat,
            Step::EndOfCombat => Step::PostcombatMain,
            Step::PostcombatMain => Step::End,
            Step::End => Step::Cleanup,
            Step::Cleanup => return None,
        })
    }
}

/// Rule 500.7: an extra turn to be taken.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ExtraTurn {
    pub player: PlayerId,
    /// What applies during that turn (rule 613.11), as abilities of the
    /// player taking it.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub rules: Vec<crate::ability::StaticAbility>,
    /// Which extra turn this is (unique in the game), for a delayed
    /// trigger about "that turn" (`DelayedAt::EndStepOfExtraTurn`).
    #[serde(default)]
    pub id: u64,
}

/// Rule 500.7: an extra turn that comes after the next turn a player
/// actually takes; it joins `TurnState::extra_turns` as that turn begins.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct ExtraTurnAfterNext {
    /// Whose next turn it comes after.
    pub after: PlayerId,
    pub turn: ExtraTurn,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct TurnState {
    /// 1 for the first turn of the game.
    pub number: u32,
    pub active_player: PlayerId,
    pub step: Step,
    /// Defending players still to declare blockers this combat (rule 509.1).
    pub blockers_pending: Vec<PlayerId>,
    /// Rule 508.1a: the attackers another player chose for the active
    /// player (`Decision::ChooseAttackers`), until they're declared.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attackers_chosen: Option<Vec<crate::ids::ObjectId>>,
    /// Rule 514.3a: a cleanup step in which players received priority is
    /// followed by another cleanup step.
    pub repeat_cleanup: bool,
    /// Rule 500.8: additional combat phases still to come this turn, in a
    /// state saved before they were kept in `phases_after` (where they are
    /// now, in their order among the other added phases); otherwise 0.
    pub extra_combat_phases: u32,
    /// Rules 500.8 / 508.1c: which creatures may attack in each additional
    /// combat phase still to come this turn (the `BeginningOfCombat`
    /// entries of `phases_after` but its bottom one), in the same order:
    /// the last comes first; `None` for one without a restriction.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_combat_attackers: Vec<Option<crate::target::ObjectFilter>>,
    /// Rules 500.8 / 603.7a: the identities of those phases, for "at the
    /// beginning of that combat" (`DelayedAt::BeginningOfAddedCombat`), in
    /// the same order; phases from saves before they had one have none.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_combat_ids: Vec<u64>,
    /// The identity of the additional combat phase this is (one of
    /// `extra_combat_ids`), or `None` for a combat phase without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub combat_phase_id: Option<u64>,
    /// Rule 508.1c: only these creatures can attack during this combat
    /// phase (an additional combat phase's restriction).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attackers_this_combat: Option<crate::target::ObjectFilter>,
    /// Rule 500.7: extra turns to be taken after this one; the last is
    /// taken first (the most recently created).
    #[serde(default)]
    pub extra_turns: Vec<ExtraTurn>,
    /// Rule 500.7: extra turns to be added directly after a turn still to
    /// come ("after that turn, that player takes an extra turn"), in the
    /// order they were created.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub extra_turns_after_next: Vec<ExtraTurnAfterNext>,
    /// Rule 500.7: the extra turn being taken now (its `ExtraTurn::id`),
    /// or `None` for a turn in the normal order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_turn: Option<u64>,
    /// While extra turns are being taken: whose turn it is next in the
    /// normal turn order once they're over (rule 500.7).
    #[serde(default)]
    pub after_extra_turns: Option<PlayerId>,
    /// Rule 506.8a: the declare attackers step has begun this turn.
    #[serde(default)]
    pub declare_attackers_began: bool,
    /// Rule 503.2: the turn's first upkeep step has ended.
    #[serde(default)]
    pub upkeep_ended: bool,
    /// Rule 614.10b: what a skipped step's or turn's replacement does, as
    /// the first thing in the next step, phase or turn that actually
    /// occurs: the effect, its controller and its source.
    #[serde(
        default,
        skip_serializing_if = "Vec::is_empty",
        deserialize_with = "null_as_empty"
    )]
    pub after_skip: Vec<(crate::effect::Effect, PlayerId, crate::ids::ObjectId)>,
    /// Rule 508.8: a creature was declared as an attacker or put onto the
    /// battlefield attacking this combat, whether or not it's still there.
    #[serde(default)]
    pub had_attackers: bool,
    /// Rule 506.8b: the declare blockers step of this combat has begun.
    #[serde(default)]
    pub blockers_declared: bool,
    /// Rule 500.9: steps added directly after the current one; the last is
    /// the most recently added and happens first.
    #[serde(default)]
    pub extra_steps: Vec<Step>,
    /// Rule 500.8: phases added after the current phase, each as the step
    /// it begins with, and after them the step the turn goes on with; the
    /// last comes first.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phases_after: Vec<Step>,
    /// Rule 500.8: an additional combat phase and main phase to be added
    /// after a later main phase this turn ("after the second main phase
    /// this turn"), each as that main phase's number this turn and the
    /// added combat phase's identity (`extra_combat_ids`), in the order
    /// they were created.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub phases_after_main_phase: Vec<(u32, u64)>,
    /// Rules 500.10 / 500.11: the current step is the only step of a phase
    /// added for it (its other steps are skipped), so the phase ends with
    /// it.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lone_step_phase: bool,

    /// Rule 725.1: an effect ended the turn; go to cleanup next.
    pub end_turn_requested: bool,
    /// Rule 725.2: an effect ended the combat phase; go to the next phase.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub end_combat_requested: bool,
    /// Rule 510.1: attackers whose controller still has to say how they
    /// assign their combat damage this combat damage step.
    #[serde(default)]
    pub damage_assignment_pending: Vec<ObjectId>,
    /// Rule 510.1: assignments already chosen this combat damage step, dealt
    /// together once every creature's is known (510.2).
    #[serde(default)]
    pub damage_assigned: Vec<(ObjectId, Vec<DamageAssignment>)>,
    /// Rule 510.4: the creatures in combat that had first strike or double
    /// strike as this combat's first-strike damage step began.
    #[serde(default)]
    pub first_strikers: Vec<ObjectId>,
}

/// Reads `null` as an empty list: states saved while `after_skip` was an
/// `Option` hold `null` there.
fn null_as_empty<'de, D, T>(d: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::Deserialize<'de>,
{
    use serde::Deserialize;
    Ok(Option::<Vec<T>>::deserialize(d)?.unwrap_or_default())
}
