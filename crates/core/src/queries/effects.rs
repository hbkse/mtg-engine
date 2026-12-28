//! What a client shows by the players rather than on a permanent or the
//! stack (`effects_view`): emblems (rule 114), effects that give a player an
//! ability or change the rules for them (rules 113.1b, 611.2), delayed
//! triggered abilities waiting for their moment (rule 603.7), and the
//! designations and counters players have (the monarch, 726; energy, 122.1).
//!
//! Every word is a message of the catalog (`i18n`, `en/effects.ftl`); the
//! cards' names and texts are their own (`i18n::card_name`,
//! `i18n::card_text`).

use super::describe::{
    about_it, capitalized, comma_list, counter_name, describe_ability, describe_cost,
    describe_effect, describe_filter, describe_filter_a, uncapitalized,
};
use super::printed;
use super::view::{object_name, player_words};
use crate::ability::{Ability, ProposedEvent, StaticAbility, Trigger, Who};
use crate::card::{CardType, OracleId};
use crate::engine::triggers::waits_for;
use crate::i18n::{self, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::ring;
use crate::player::Player;
use crate::state::{Decision, DelayedAt, DelayedTrigger, Duration, EffectOrigin, GameState};
use crate::target::ControllerFilter;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// What kind of thing an `EffectView` is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum EffectViewKind {
    /// Rule 114: an emblem in the command zone.
    Emblem,
    /// Rules 113.1b / 611.2: a continuous effect on a player or on the game
    /// ("can't gain life for the rest of the game", "no maximum hand
    /// size", "skips their next turn").
    Effect,
    /// Rule 603.7: a delayed triggered ability that hasn't triggered yet
    /// ("at the beginning of the next end step, sacrifice it").
    DelayedTrigger,
    /// Rule 603.3: a triggered ability that has triggered and waits to be
    /// put on the stack, while another before it asks its modes or targets
    /// or a spell or ability is still resolving.
    WaitingTrigger,
    /// A designation a player has: the monarch (rule 726), the initiative
    /// (727), the city's blessing (702.131c), an enduring story (702.195b),
    /// their speed (702.179).
    Designation,
    /// Rule 122.1: a kind of counter a player has, `EffectView::count` of
    /// them.
    Counters,
}

/// Something a client shows by a player's avatar because no permanent or
/// stack entry shows it (`effects_view`). Every string is
/// words to show.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct EffectView {
    pub kind: EffectViewKind,
    /// The player it concerns: an emblem's owner, the player an effect
    /// applies to, a delayed trigger's controller, the player with the
    /// designation or the counters.
    pub player: PlayerId,
    /// A short title ("The Ring", "Emblem", "Can't gain life", "Delayed
    /// trigger", "The monarch", "energy").
    pub label: String,
    /// What it does, in words: what the emblem named The Ring says so far
    /// (rule 701.54c), a line for each ability; the text of the ability that
    /// created it when there is one (a hover's body), else the engine's
    /// description. Empty for what does nothing by itself (energy), and
    /// where only its source's card (`source_card`) has the words.
    pub text: String,
    /// How many counters there are.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub count: Option<u32>,
    /// The card printed to stand for it, for an image (a token's oracle id in
    /// the display data): The Ring, The Monarch, Energy Reserve.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub card: Option<OracleId>,
    /// It's that card's other face: The Initiative is on the back of
    /// Undercity, and Max Speed of Start Your Engines!
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub other_face: bool,
    /// The permanents it's about: the Ring-bearer, the creature a delayed
    /// trigger waits for ("when it dies").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub about: Vec<ObjectId>,
    /// How long it lasts, in words ("for the rest of the game", "until end
    /// of turn", "until your next turn"); `None` when it lasts until it
    /// has done its work (a delayed trigger that triggers once).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub duration: Option<String>,
    /// When it happens, for a delayed trigger ("At the beginning of the
    /// next end step").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub when: Option<String>,
    /// The name of the object whose spell or ability created it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_name: Option<String>,
    /// That object's id when it was created (it may have left since,
    /// rule 400.7).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<ObjectId>,
    /// That object's card, for an image and hover (the display data's
    /// oracle id); `None` for a token without one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_card: Option<OracleId>,
}

impl EffectView {
    /// An entry with nothing more to say of it.
    fn new(kind: EffectViewKind, player: PlayerId, label: String, text: String) -> EffectView {
        EffectView {
            kind,
            player,
            label,
            text,
            count: None,
            card: None,
            other_face: false,
            about: vec![],
            duration: None,
            when: None,
            source_name: None,
            source: None,
            source_card: None,
        }
    }
}

/// The cards printed to stand for a designation or a kind of counter.
const THE_MONARCH: &str = "7c934091-1bc7-4458-acef-fdac62ec3df1";
const THE_INITIATIVE: &str = "36b61021-72f0-4c22-a41d-9b2f093d7ca8";
const CITYS_BLESSING: &str = "73d60ab9-1c38-4592-a5b5-ab84788bcc84";
const ENDURING_STORY: &str = "4f8c2b5a-0d07-42c7-812c-f3ee931784f2";
const START_YOUR_ENGINES: &str = "a0ddfd98-17ca-4327-b4db-8188af39f0f8";
const POISON_COUNTER: &str = "60acebe2-e1e5-478a-ab88-6a9c1409bca5";
const ENERGY_RESERVE: &str = "a91a6a32-3a82-4da0-8c80-1fe1ddebe915";
const RADIATION: &str = "7926aa44-a2f1-416a-a4b7-1a6991c15879";
const EXPERIENCE: &str = "36403fd7-dad1-4c98-b52b-1150d9d566e5";

/// The designations and the counters `p` has.
fn has(state: &GameState, p: &Player) -> Vec<EffectView> {
    let designation = |label: String, text: String, card| EffectView {
        card: Some(OracleId::from_static(card)),
        ..EffectView::new(EffectViewKind::Designation, p.id, label, text)
    };
    let mut out = vec![];
    // Rule 726.2.
    if state.monarch == Some(p.id) {
        out.push(designation(
            tr!("turn-monarch"),
            tr!("effects-monarch"),
            THE_MONARCH,
        ));
    }
    // Rule 727.2.
    if state.initiative == Some(p.id) {
        out.push(EffectView {
            other_face: true,
            ..designation(
                tr!("turn-initiative"),
                tr!("effects-initiative"),
                THE_INITIATIVE,
            )
        });
    }
    // Rules 702.131c / 702.195b: only cards say what they're for.
    if p.citys_blessing {
        out.push(designation(
            tr!("turn-citys-blessing"),
            String::new(),
            CITYS_BLESSING,
        ));
    }
    if p.enduring_story {
        out.push(designation(
            tr!("turn-enduring-story"),
            String::new(),
            ENDURING_STORY,
        ));
    }
    // Rule 702.179d.
    if let Some(speed) = p.speed {
        out.push(EffectView {
            other_face: speed == 4,
            ..designation(
                tr!("effects-label-speed", speed = speed),
                tr!("effects-speed"),
                START_YOUR_ENGINES,
            )
        });
    }
    for (kind, n) in p.counters.iter().filter(|(_, n)| **n > 0) {
        let (text, card) = match kind.key() {
            // Rule 704.5c.
            "poison" => (tr!("effects-poison"), Some(POISON_COUNTER)),
            // Rule 729.1.
            "rad" => (tr!("effects-rad"), Some(RADIATION)),
            "energy" => (String::new(), Some(ENERGY_RESERVE)),
            "experience" => (String::new(), Some(EXPERIENCE)),
            _ => (String::new(), None),
        };
        out.push(EffectView {
            count: Some(*n),
            card: card.map(OracleId::from_static),
            ..EffectView::new(EffectViewKind::Counters, p.id, counter_name(kind), text)
        });
    }
    out
}

/// "you" when `p` is `viewer`, else "other": the `$person` of a message,
/// which picks the verb's form ("you lose", "your opponent loses").
pub(crate) fn person(viewer: Option<PlayerId>, p: PlayerId) -> &'static str {
    if viewer == Some(p) { "you" } else { "other" }
}

/// A player's possessive for `viewer`: "your", "your opponent's", "Ann's".
pub(crate) fn possessive(state: &GameState, viewer: Option<PlayerId>, p: PlayerId) -> String {
    tr!(
        "effects-possessive",
        person = person(viewer, p),
        player = player_words(state, viewer, p)
    )
}

/// Rule 611.2: how long an effect lasts, in words.
pub fn duration_words(state: &GameState, viewer: Option<PlayerId>, d: &Duration) -> String {
    let name = |id: &ObjectId| object_name(state, *id);
    let whose = |p: &PlayerId| possessive(state, viewer, *p);
    match d {
        Duration::UntilEndOfTurn => tr!("effects-duration-end-of-turn"),
        Duration::UntilEndOfCombat => tr!("effects-duration-end-of-combat"),
        Duration::UntilResolved => tr!("effects-duration-until-resolved"),
        Duration::Permanent => tr!("effects-duration-rest-of-game"),
        Duration::WhileAttached(id) => tr!("effects-duration-while-attached", name = name(id)),
        Duration::UntilYourNextTurn(p) => {
            tr!("effects-duration-until-next-turn", whose = whose(p))
        }
        Duration::UntilCast(id) => tr!("effects-duration-until-cast", name = name(id)),
        Duration::UntilEndOfYourNextTurn { player, .. } => tr!(
            "effects-duration-until-end-of-next-turn",
            whose = whose(player)
        ),
        Duration::WhileOnBattlefield(id) => {
            tr!("effects-duration-while-on-battlefield", name = name(id))
        }
        Duration::UntilTurnedFaceDown(id) => {
            tr!("effects-duration-until-turned-face-down", name = name(id))
        }
        Duration::WhileControlledBy { object, player } => tr!(
            "effects-duration-while-controlled",
            person = person(viewer, *player),
            player = player_words(state, viewer, *player),
            name = name(object)
        ),
        Duration::WhileMonarch(player) => tr!(
            "effects-duration-while-monarch",
            person = person(viewer, *player),
            player = player_words(state, viewer, *player)
        ),
        Duration::WhileMatches { object, .. } => {
            tr!("effects-duration-while-matches", name = name(object))
        }
        Duration::ThroughNextUntapStep(Some(p)) => {
            tr!("effects-duration-through-next-untap", whose = whose(p))
        }
        Duration::ThroughNextUntapStep(None) => {
            tr!("effects-duration-through-controller-untap")
        }
        Duration::ThroughNextUntapSteps {
            player: Some(p),
            steps,
        } => {
            tr!(
                "effects-duration-through-next-untaps",
                whose = whose(p),
                steps = *steps
            )
        }
        Duration::ThroughNextUntapSteps {
            player: None,
            steps,
        } => {
            tr!("effects-duration-through-controller-untaps", steps = *steps)
        }
        Duration::UntilNextUntapStep(Some(p)) => {
            tr!("effects-duration-until-next-untap", whose = whose(p))
        }
        Duration::UntilNextUntapStep(None) => tr!("effects-duration-until-controller-untap"),
        Duration::UntilNextUpkeep(p) => {
            tr!("effects-duration-until-next-upkeep", whose = whose(p))
        }
        Duration::ThroughNextUpkeep { player, .. } => tr!(
            "effects-duration-until-end-of-next-upkeep",
            whose = whose(player)
        ),
        Duration::UntilEndOfNextTurn { turn } if state.turn.number > *turn => {
            tr!("effects-duration-end-of-turn")
        }
        Duration::UntilEndOfNextTurn { .. } => tr!("effects-duration-this-turn-and-next-turn"),
        Duration::UntilASpellIsCast { spells, .. } => tr!(
            "effects-duration-until-a-player-casts",
            what = describe_filter_a(spells)
        ),
        Duration::UntilNextEndStep => tr!("effects-duration-until-next-end-step"),
        d @ Duration::DuringNextTurn { .. } if d.in_effect(state) => {
            tr!("effects-duration-this-turn")
        }
        Duration::DuringNextTurn { player, .. } => {
            tr!("effects-duration-during-next-turn", whose = whose(player))
        }
        Duration::ThroughNextCombatPhase { began: true, .. }
        | Duration::ThroughAddedCombatPhase { began: true, .. } => {
            tr!("effects-duration-end-of-combat")
        }
        Duration::ThroughNextCombatPhase { player, .. } => {
            tr!("effects-duration-during-next-combat", whose = whose(player))
        }
        Duration::ThroughAddedCombatPhase { .. } => {
            tr!("effects-duration-during-added-combat")
        }
        Duration::WhileResolving { spell, .. } => {
            tr!("effects-duration-while-it-resolves", name = name(spell))
        }
    }
}

/// An ability a player has (rule 113.1b), in words, without its subject
/// ("can't gain life"); `person` picks the verb's form.
fn player_ability_words(
    state: &GameState,
    viewer: Option<PlayerId>,
    a: &StaticAbility,
    person: &str,
) -> Option<String> {
    Some(match a {
        // Rule 724.1: "you control target player".
        StaticAbility::ForPlayers {
            players: ControllerFilter::Specific(p),
            ability,
        } if **ability == StaticAbility::Controlled => tr!(
            "effects-player-controls",
            person = person,
            whom = player_words(state, viewer, *p)
        ),
        // Rule 701.38a: "you choose how each player votes".
        StaticAbility::ForPlayers { ability, .. } if **ability == StaticAbility::VotesChosen => {
            tr!("effects-player-chooses-votes", person = person)
        }
        StaticAbility::Cant(events) => match &events[..] {
            [ProposedEvent::LifeGained { who: Who::You, .. }] => {
                tr!("effects-player-cant-gain-life")
            }
            [
                ProposedEvent::CountersPut {
                    counter: None,
                    on_players: Some(Who::You),
                    ..
                },
            ] => tr!("effects-player-cant-get-counters"),
            [
                ProposedEvent::CountersPut {
                    counter: Some(kind),
                    on_players: Some(Who::You),
                    ..
                },
            ] => tr!(
                "effects-player-cant-get-counters-of-kind",
                kind = crate::engine::log::counter(kind).render()
            ),
            [ProposedEvent::SearchLibrary { who: Who::You, .. }] => {
                tr!("effects-player-cant-search-libraries")
            }
            _ => return None,
        },
        StaticAbility::NoMaximumHandSize => {
            tr!("effects-player-no-maximum-hand-size", person = person)
        }
        StaticAbility::CantPlayFromHand => {
            tr!("effects-player-cant-play-from-hand", person = person)
        }
        StaticAbility::AnyTypeForOneManaCost => {
            tr!("effects-player-any-type-for-one-mana-cost")
        }
        StaticAbility::CantCast { spells, .. } => {
            tr!("effects-player-cant-cast", what = describe_filter_a(spells))
        }
        StaticAbility::CantPlayLands {
            from: Some(crate::target::FilterZone::Graveyard),
            ..
        } => tr!("effects-player-cant-play-lands-from-graveyards"),
        StaticAbility::CantPlayLands { .. } => tr!("effects-player-cant-play-lands"),
        StaticAbility::CantCastFrom { filter, .. }
            if filter.zone == crate::target::FilterZone::Graveyard =>
        {
            tr!("effects-player-cant-cast-from-graveyards")
        }
        StaticAbility::PlayFromOtherGraveyardsAsYours => {
            tr!("effects-player-plays-from-other-graveyards")
        }
        StaticAbility::IgnoresEffectOf { .. } => {
            tr!("effects-player-ignores-effect", person = person)
        }
        // Any other says what it does itself (`describe_ability`).
        _ => return None,
    })
}

/// What a spell gains from an effect waiting for it (rule 611.2f), as a
/// predicate ("can't be countered", "gains flying").
fn next_spell_words(a: &Ability) -> String {
    match a {
        Ability::Static(StaticAbility::Cant(events))
            if matches!(&events[..], [ProposedEvent::SpellCountered { .. }]) =>
        {
            tr!("effects-next-spell-cant-be-countered")
        }
        Ability::Static(StaticAbility::CastAsThoughFlash { .. }) => {
            tr!("effects-next-spell-flash")
        }
        Ability::Static(StaticAbility::SpellAlternativeCost { cost, other, .. }) => {
            let mana = (other.is_empty() || cost.mana_value() > 0).then(|| cost.to_string());
            let parts = mana.into_iter().chain(other.iter().map(describe_cost));
            tr!(
                "effects-next-spell-alternative-cost",
                cost = comma_list(parts.collect())
            )
        }
        Ability::Static(_) => tr!("effects-next-spell-gains-an-ability"),
        other => tr!(
            "effects-next-spell-gains",
            ability = uncapitalized(&describe_ability(other))
        ),
    }
}

/// Rule 603.7: when a delayed triggered ability triggers, in words
/// ("At the beginning of the next end step").
fn delayed_at_words(state: &GameState, viewer: Option<PlayerId>, d: &DelayedTrigger) -> String {
    let who = || player_words(state, viewer, d.controller);
    let person = person(viewer, d.controller);
    match &d.at {
        DelayedAt::NextEndStep => tr!("effects-at-next-end-step"),
        DelayedAt::EndOfCombat => tr!("effects-at-end-of-combat"),
        DelayedAt::NextUpkeep => tr!("effects-at-next-upkeep"),
        DelayedAt::NextCleanup => tr!("effects-at-next-cleanup"),
        DelayedAt::LoseControl { .. } | DelayedAt::LoseControlOfSource => {
            tr!("effects-at-lose-control", person = person, player = who())
        }
        DelayedAt::YouNextCast(f) => tr!(
            "effects-at-next-cast",
            person = person,
            player = who(),
            what = describe_filter_a(f)
        ),
        DelayedAt::TapsForManaThisTurn(taps) => {
            use crate::ability::Who;
            let what = describe_filter_a(&taps.what);
            let one = match taps.who {
                Who::You => Some(d.controller),
                Who::Player(p) => Some(p),
                Who::Opponent => state.players_in_game().find(|p| *p != d.controller),
                Who::Any | Who::TargetPlayer(_) | Who::EnchantedPlayer => None,
            };
            match one {
                Some(p) => tr!(
                    "effects-at-tap-for-mana",
                    person = self::person(viewer, p),
                    player = player_words(state, viewer, p),
                    what = what
                ),
                None => tr!("effects-at-anyone-taps-for-mana", what = what),
            }
        }
        DelayedAt::LeavesBattlefield {
            to_graveyard,
            to_exile,
            elsewhere,
            ..
        } => match (to_graveyard, to_exile, elsewhere) {
            (_, _, true) | (false, false, false) => tr!("effects-at-leaves"),
            (true, true, false) => tr!("effects-at-dies-or-exiled"),
            (true, false, false) => tr!("effects-at-dies"),
            (false, true, false) => tr!("effects-at-exiled"),
        },
        DelayedAt::WheneverUntilYourNextTurn(_)
        | DelayedAt::WheneverUntilEndOfYourNextTurn(_)
        | DelayedAt::WheneverForRestOfGame(_)
        | DelayedAt::WheneverForAsLongAs { .. }
        | DelayedAt::WheneverThisTurn(_) => tr!("effects-at-whenever"),
        DelayedAt::NextTime(trigger) => next_step_words(state, viewer, d.controller, trigger)
            .unwrap_or_else(|| tr!("effects-at-next-time")),
        DelayedAt::EndStepOfYourNextTurn => tr!(
            "effects-at-end-step-of-next-turn",
            whose = possessive(state, viewer, d.controller)
        ),
        DelayedAt::EndStepOfExtraTurn(_) => tr!("effects-at-end-step-of-extra-turn"),
        DelayedAt::StepOfYourNextTurn(step) => tr!(
            "effects-at-step-of-next-turn",
            step = step.to_string(),
            whose = possessive(state, viewer, d.controller)
        ),
        DelayedAt::StepOfNextTurnOf(step, crate::effect::PlayerRef::Specific(p)) => tr!(
            "effects-at-step-of-next-turn",
            step = step.to_string(),
            whose = possessive(state, viewer, *p)
        ),
        DelayedAt::StepOfNextTurnOf(step, _) => tr!(
            "effects-at-step-of-next-turn-of-that-player",
            step = step.to_string()
        ),
        DelayedAt::BeginningOfAddedCombat(_) => tr!("effects-at-beginning-of-added-combat"),
        DelayedAt::NextEndStepOf(crate::effect::PlayerRef::Specific(p)) => tr!(
            "effects-at-next-end-step-of",
            whose = possessive(state, viewer, *p)
        ),
        DelayedAt::NextEndStepOf(_) => tr!("effects-at-next-end-step-of-that-player"),
    }
}

/// "At the beginning of your next upkeep step", for a trigger as a step
/// begins (rule 603.2b); `None` for any other.
fn next_step_words(
    state: &GameState,
    viewer: Option<PlayerId>,
    controller: PlayerId,
    trigger: &Trigger,
) -> Option<String> {
    use crate::effect::PlayerRef;
    use crate::event::{EventKind, EventPredicate};
    let Trigger::On(event) = trigger else {
        return None;
    };
    let (step, whose) = match event.when.as_slice() {
        _ if event.kind != EventKind::StepBegan => return None,
        [EventPredicate::Step(step)] => {
            return Some(tr!("effects-at-next-step", step = step.to_string()));
        }
        [EventPredicate::Step(step), whose] => (step.to_string(), whose),
        _ => return None,
    };
    let whose = match whose {
        EventPredicate::Player(Who::Any) => {
            return Some(tr!("effects-at-next-step", step = step));
        }
        EventPredicate::Player(Who::You) | EventPredicate::PlayerIs(PlayerRef::Controller) => {
            Some(controller)
        }
        EventPredicate::Player(Who::Opponent) => state.players_in_game().find(|p| *p != controller),
        EventPredicate::Player(Who::Player(p))
        | EventPredicate::PlayerIs(PlayerRef::Specific(p)) => Some(*p),
        EventPredicate::Player(_) | EventPredicate::PlayerIs(_) => None,
        _ => return None,
    };
    Some(match whose {
        Some(p) => tr!(
            "effects-at-next-step-of",
            whose = possessive(state, viewer, p),
            step = step
        ),
        None => tr!("effects-at-next-step-of-that-player", step = step),
    })
}

/// Rule 603.7b: how long a delayed triggered ability with a stated
/// duration lasts; `None` for one that triggers once.
fn delayed_duration(
    state: &GameState,
    viewer: Option<PlayerId>,
    d: &DelayedTrigger,
) -> Option<String> {
    let whose = || possessive(state, viewer, d.controller);
    match &d.at {
        DelayedAt::WheneverUntilYourNextTurn(_) => {
            Some(tr!("effects-duration-until-next-turn", whose = whose()))
        }
        DelayedAt::WheneverUntilEndOfYourNextTurn(_) => Some(tr!(
            "effects-duration-until-end-of-next-turn",
            whose = whose()
        )),
        DelayedAt::WheneverForRestOfGame(_) => Some(tr!("effects-duration-rest-of-game")),
        DelayedAt::WheneverForAsLongAs {
            duration: Some(duration),
            ..
        } => Some(duration_words(state, viewer, duration)),
        DelayedAt::WheneverForAsLongAs { .. } => Some(tr!("effects-duration-for-as-long-as")),
        DelayedAt::WheneverThisTurn(_) | DelayedAt::TapsForManaThisTurn(_) => {
            Some(tr!("effects-duration-this-turn"))
        }
        _ if d.this_turn => Some(tr!("effects-duration-this-turn")),
        _ => None,
    }
}

/// The name of the object `id` was: as it is or last existed, else `recorded` (its name in English when it was seen), as
/// for a card in a hand or library, which not everyone sees (400.2).
fn source_name(state: &GameState, id: ObjectId, recorded: &str) -> String {
    let known = match state.object(id) {
        Some(o) => !matches!(
            o.zone,
            crate::zone::Zone::Hand(_) | crate::zone::Zone::Library(_)
        ),
        None => state.last_known.contains_key(&id),
    };
    if known {
        object_name(state, id)
    } else {
        i18n::card_name(recorded)
    }
}

/// An entry's source fields from its origin, or from `source` itself.
fn source_fields(
    state: &GameState,
    origin: Option<&EffectOrigin>,
    source: Option<(ObjectId, &str)>,
) -> (Option<String>, Option<ObjectId>, Option<OracleId>) {
    match (origin, source) {
        (Some(o), _) => (
            Some(source_name(state, o.source, &o.name)),
            Some(o.source),
            o.oracle_id.clone(),
        ),
        (None, Some((id, name))) => (
            Some(source_name(state, id, name)),
            Some(id),
            super::stack::card_of(state, id),
        ),
        (None, None) => (None, None, None),
    }
}

/// The printed text of the spell or ability that made an effect.
fn origin_text(origin: Option<&EffectOrigin>) -> Option<String> {
    origin.and_then(|g| g.text.as_deref()).map(i18n::card_text)
}

/// Lines of text, one message (`effects-ability-lines`).
fn lines(items: Vec<String>) -> String {
    items
        .into_iter()
        .rev()
        .reduce(|rest, first| tr!("effects-ability-lines", first = first, rest = rest))
        .unwrap_or_default()
}

/// The effects a client shows by the players because no permanent or
/// stack entry shows them, for `viewer` (whose words "you" are): each
/// emblem (rule 114) and each object in the command zone that gives a
/// player abilities until end of turn (`Effect::GrantPlayerAbilities`),
/// each continuous effect that gives a player an ability (rules 113.1b,
/// 611.2: "can't gain life for the rest of the game"), the turns,
/// steps and combat phases a player skips (500.11), the effects waiting
/// for a player's next spell (611.2f), each delayed triggered ability that
/// hasn't triggered yet (603.7), and each designation and kind of counter a
/// player has. Effects on permanents are in
/// `board_view` (`PermanentView::temporary`), and spells and abilities on
/// the stack in `stack_view`. In order: by player, then as created.
pub fn effects_view(state: &GameState, viewer: Option<PlayerId>) -> Vec<EffectView> {
    let mut out: Vec<EffectView> = vec![];
    // Rule 114.1: emblems; rule 113.1b: abilities a player has until end of
    // turn, kept on an object in the command zone.
    for id in &state.command {
        let Some(o) = state.object(*id) else { continue };
        // A card there is shown as a card. Rule 309.3: a dungeon is there too,
        // and `dungeon_view` shows it.
        if o.is_card_in_command_zone() || o.card.has_type(CardType::Dungeon) {
            continue;
        }
        // A static ability has no words but its card's.
        let abilities: Vec<String> = (o.card.abilities.iter())
            .filter(|a| !matches!(a, Ability::Static(_)))
            .map(describe_ability)
            .collect();
        let (source_name, source, source_card) = source_fields(state, o.origin.as_ref(), None);
        let view = if o.gives_player_abilities {
            let Some(effect) = state
                .effect_giving(o)
                // About certain objects: shown with those.
                .filter(|e| e.affected.is_empty())
            else {
                continue;
            };
            let duration = duration_words(state, viewer, &effect.duration);
            // What the player can or can't do, when the ability says that.
            let of_the_player = |person: &str| match o.card.abilities.as_slice() {
                [Ability::Static(st)] => player_ability_words(state, viewer, st, person),
                _ => None,
            };
            let text = origin_text(o.origin.as_ref()).unwrap_or_else(|| {
                match of_the_player(person(viewer, o.controller)) {
                    Some(what) => capitalized(&tr!(
                        "effects-player-ability-text",
                        player = player_words(state, viewer, o.controller),
                        what = what,
                        duration = duration.clone()
                    )),
                    None => lines(abilities.clone()),
                }
            });
            EffectView {
                kind: EffectViewKind::Effect,
                player: o.controller,
                label: of_the_player("other")
                    .map(|what| capitalized(&what))
                    .or_else(|| abilities.first().cloned())
                    .or_else(|| source_name.clone())
                    .unwrap_or_else(|| tr!("effects-label-until-end-of-turn")),
                text,
                count: None,
                card: None,
                other_face: false,
                about: vec![],
                duration: Some(duration),
                when: None,
                source_name,
                source,
                source_card,
            }
        } else if ring::is_the_ring(o) {
            EffectView {
                kind: EffectViewKind::Emblem,
                player: o.owner,
                label: i18n::card_name(&o.card.name),
                text: lines(ring::lines(state, o.owner).map(i18n::card_text).collect()),
                count: None,
                card: Some(ring::THE_RING_CARD),
                other_face: false,
                about: ring::bearers(state, o.owner),
                duration: None,
                when: None,
                source_name,
                source,
                source_card,
            }
        } else {
            EffectView {
                kind: EffectViewKind::Emblem,
                player: o.owner,
                label: object_name(state, *id),
                text: (o.origin.as_ref())
                    .and_then(printed::emblem)
                    .unwrap_or_else(|| lines(abilities)),
                count: None,
                card: None,
                other_face: false,
                about: vec![],
                duration: None,
                when: None,
                source_name,
                source,
                source_card,
            }
        };
        out.push(view);
    }
    // Rule 611.2f: effects waiting for a player's next spell.
    for (player, filter, ability) in &state.next_spell_effects {
        let text = tr!(
            "effects-next-spell",
            person = person(viewer, *player),
            player = player_words(state, viewer, *player),
            what = describe_filter(filter),
            gains = next_spell_words(ability)
        );
        out.push(EffectView {
            duration: Some(tr!("effects-duration-this-turn")),
            ..EffectView::new(
                EffectViewKind::Effect,
                *player,
                tr!("effects-label-next-spell"),
                text,
            )
        });
    }
    // Rules 402.2 / 500.11: rule changes kept on the player.
    for p in &state.players {
        let mut flags: Vec<(String, String, Option<String>)> = vec![];
        let who = || player_words(state, viewer, p.id);
        let person = person(viewer, p.id);
        let whose = || possessive(state, viewer, p.id);
        if p.turns_to_skip > 0 {
            flags.push((
                tr!("effects-label-skips-turns", count = p.turns_to_skip),
                capitalized(&tr!(
                    "effects-skips-turns",
                    person = person,
                    player = who(),
                    whose = whose(),
                    count = p.turns_to_skip
                )),
                None,
            ));
        }
        for (count, duration) in [
            (p.combat_phases_to_skip, None),
            (
                p.combat_phases_to_skip_this_turn,
                Some(tr!("effects-duration-this-turn")),
            ),
        ] {
            if count > 0 {
                flags.push((
                    tr!("effects-label-skips-combats", count = count),
                    capitalized(&tr!(
                        "effects-skips-combats",
                        person = person,
                        player = who(),
                        whose = whose(),
                        count = count
                    )),
                    duration,
                ));
            }
        }
        // Rule 500.7: "after that turn, that player takes an extra turn".
        for _ in (state.turn.extra_turns_after_next.iter()).filter(|t| t.turn.player == p.id) {
            flags.push((
                tr!("effects-label-extra-turn-after-next"),
                capitalized(&tr!(
                    "effects-extra-turn-after-next",
                    person = person,
                    player = who(),
                    whose = whose()
                )),
                None,
            ));
        }
        for step in &p.skip_next {
            flags.push((
                tr!("effects-label-skips-step", step = step.to_string()),
                capitalized(&tr!(
                    "effects-skips-step",
                    person = person,
                    player = who(),
                    whose = whose(),
                    step = step.to_string()
                )),
                None,
            ));
        }
        for (label, text, duration) in flags {
            out.push(EffectView {
                duration,
                ..EffectView::new(EffectViewKind::Effect, p.id, label, text)
            });
        }
    }
    // Rule 603.7: delayed triggered abilities waiting for their moment.
    for d in &state.delayed_triggers {
        let when = delayed_at_words(state, viewer, d);
        let (source_name, source, source_card) = source_fields(
            state,
            d.origin.as_ref(),
            (d.source != ObjectId::NONE).then_some((d.source, d.source_name.as_str())),
        );
        let text = printed::waiting(d).unwrap_or_else(|| {
            tr!(
                "effects-delayed-text",
                when = when.clone(),
                effect = about_it(!d.target_specs.is_empty(), || describe_effect(&d.effect))
            )
        });
        let about = match &d.at {
            DelayedAt::LeavesBattlefield { target, .. } => waits_for(d, target),
            _ => None,
        };
        let about = about.into_iter().collect();
        out.push(EffectView {
            kind: EffectViewKind::DelayedTrigger,
            player: d.controller,
            label: tr!("effects-label-delayed-trigger"),
            text,
            count: None,
            card: None,
            other_face: false,
            about,
            duration: delayed_duration(state, viewer, d),
            when: Some(when),
            source_name,
            source,
            source_card,
        });
    }
    // Rule 603.3: those that have, waiting to go on the stack, in the order
    // they will; not the one that's being put there (`Request::asker`).
    let being_put = matches!(
        state.pending,
        Some(Decision::TriggerTargets { spell: None, .. } | Decision::TriggerMode { .. })
    );
    for t in state.pending_triggers.iter().skip(being_put.into()) {
        let source = (t.source != ObjectId::NONE).then_some((t.source, t.source_name.as_str()));
        let origin = t.created_by.as_ref().map(|by| &by.origin);
        let (source_name, source, source_card) = source_fields(state, origin, source);
        out.push(EffectView {
            when: Some(tr!("effects-when-triggered")),
            source_name,
            source,
            source_card,
            ..EffectView::new(
                EffectViewKind::WaitingTrigger,
                t.controller,
                tr!("effects-label-waiting-trigger"),
                super::stack::trigger_text(t),
            )
        });
    }
    out.extend(state.players.iter().flat_map(|p| has(state, p)));
    // A stable sort: by player, each player's in the order above.
    out.sort_by_key(|v| v.player);
    out
}
