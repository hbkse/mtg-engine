//! Views: what a client shows of a state beyond its JSON, which has only
//! printed characteristics: each permanent as it is now (rule 613: after
//! continuous effects) and a card's summary for search.
//!
//! Every word is a message of the catalog (`i18n`, `en/view.ftl`); the
//! cards' names, texts and subtypes are their own
//! (`i18n::card_name`, `i18n::card_text`, `i18n::subtype`).

use super::describe::{
    and_list, capitalized, card_type_name, counter_name, describe_ability, describe_filter_a,
    describe_filter_plural, keyword_name, supertype_name,
};
use super::effects::{person, possessive};
use crate::ability::{Ability, Keyword, Restriction, StaticAbility, TapCost, Who};
use crate::card::{CardDefinition, CardType, Supertype};
use crate::engine::asker::Asker;
use crate::i18n::{self, Arg, tr};
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::face_down::FaceDown;
use crate::state::GameState;
use crate::target::{FilterZone, Predicate, SourceRelation};
use crate::turn::Step;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A permanent as it is now (rule 613: after continuous effects), for
/// display: the state JSON only has printed characteristics. Its strings
/// are words to show.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct PermanentView {
    pub id: ObjectId,
    /// Its name now: a flipped or transformed
    /// permanent's is the half or face that's up (710.2, 712.8d). Empty for
    /// one without a name (708.2a).
    #[serde(default)]
    pub name: String,
    /// Its supertypes, types and subtypes now, as a card prints them
    /// ("Legendary Creature — Rat Wizard").
    #[serde(default)]
    pub type_line: String,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub types: Vec<CardType>,
    /// Its subtypes as the rules name them (English, the data's: "Elf");
    /// `subtype_names` has them in words.
    pub subtypes: Vec<String>,
    /// Its subtypes as shown, in the order of `subtypes`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtype_names: Vec<String>,
    /// Its keywords (`keyword_names` has them in words).
    pub keywords: Vec<Keyword>,
    /// Effects on it that end this turn (rule 514.2), for display:
    /// "+2/+0", "double strike", "can't block".
    pub temporary: Vec<String>,
    /// What it is or has now that its card doesn't show, in words, beside
    /// what ends this turn (`temporary`): a supertype, card type, subtype,
    /// color or keyword it has gained ("legendary", "creature", "Food",
    /// "blue", "haste"),
    /// "not legendary" (a copy that isn't), "no abilities". Empty while it's
    /// face down.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub gained: Vec<String>,
    /// Rule 310.4c: a battle's defense (its defense counters); `None` for
    /// anything that isn't a battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense: Option<u32>,
    /// Rules 310.9 / 310.9e: the player who protects this battle.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protector: Option<crate::ids::PlayerId>,
    /// The designations it has that aren't characteristics, for display
    /// (each a marker effects can identify): "solved" (720.3b),
    /// "suspected" (701.60b), "renowned" (702.112b), "harnessed"
    /// (701.64b), "saddled" (702.171b), "prepared" (723.3a).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub designations: Vec<String>,
    /// Its keywords in words, in the order of `keywords` ("double strike",
    /// "ward {2}"), then the keyword abilities of a quality ("desertwalk",
    /// "bands with other legendary creatures").
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub keyword_names: Vec<String>,
    /// The counters on it (rule 122.1), each kind with its name ("+1/+1",
    /// "-1/-1", "loyalty", "oil") and how many.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub counters: Vec<CounterView>,
    /// Rules 302.6 / 702.10b: it's a creature its controller hasn't
    /// controlled continuously since their most recent turn began, without
    /// haste: it can't attack or pay {T} costs.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub summoning_sick: bool,
    /// Rule 708.2a: what it is face down, when it is ("a face-down 2/2
    /// creature with ward {2}, disguise").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub face_down: Option<String>,
    /// Rules 110.5 / 710.3: it's flipped (a flip card is shown upside down).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flipped: bool,
    /// Choices made for it as it entered or as its abilities resolved
    /// (rules 614.12a, 607.2d), in words ("chosen creature type: Elf",
    /// "chosen color: red"); a secret choice reads "chosen creature type:
    /// Elf, chosen secretly", or "a creature type chosen secretly" where
    /// the state doesn't show it (ask for a player's view of the game,
    /// `GameState::view_for`, to keep it hidden from the others).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub chosen: Vec<String>,
    /// Rules 310.9 / 310.9e: who protects this battle, in words ("protected
    /// by you", "protected by your opponent" for the viewer, else the
    /// player's name).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protector_label: Option<String>,
    /// Rules 506.3 / 508.1b: what it attacks when that's a permanent
    /// ("attacks Name").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attacks: Option<String>,
    /// Rules 702.22c-f: the other creatures in its attacking band now.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub banded_with: Vec<ObjectId>,
    /// Its band in a word or two: "band", or "band 1", "band 2" when
    /// several attack.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub band_label: Option<String>,
    /// Who is in it ("in a band with Mesa Pegasus and Pikemen").
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub band_detail: Option<String>,
    /// Rules 701.42a / 713.1a: a melded permanent's two cards (by oracle
    /// id, front faces), which together show its combined back face. Rule
    /// 702.140e: a mutated permanent's cards other than the one it looks
    /// like, topmost first, those the viewer may see. Empty for any other
    /// permanent.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub melded: Vec<crate::card::OracleId>,
}

/// A kind of counter on an object, with how many (`PermanentView`,
/// `CardCountersView`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CounterView {
    /// The kind in words ("+1/+1", "oil").
    pub label: String,
    pub count: u32,
}

/// The counters on `o` in words, each kind it has.
fn counters_on(o: &crate::object::GameObject) -> Vec<CounterView> {
    o.counters
        .iter()
        .filter(|(_, n)| **n > 0)
        .map(|(k, n)| CounterView {
            label: counter_name(k).to_string(),
            count: *n,
        })
        .collect()
}

/// Every permanent's current characteristics, keyed by object id.
pub fn board_view(state: &GameState) -> BTreeMap<u32, PermanentView> {
    board_view_for(state, None)
}

/// A player in words for `viewer`: "you", "your opponent" (two players),
/// or their name (no viewer, or more players).
pub(crate) fn player_words(state: &GameState, viewer: Option<PlayerId>, p: PlayerId) -> String {
    match viewer {
        Some(v) if v == p => tr!("player-you"),
        Some(_) if state.players.len() == 2 => tr!("player-your-opponent"),
        _ => tr!(
            "view-player-name",
            name = state
                .players
                .iter()
                .find(|x| x.id == p)
                .map_or_else(|| p.to_string(), |x| crate::i18n::player_name(&x.name))
        ),
    }
}

/// The name of the object `id` (as it is, or as it last existed): its
/// card's name, or, face down, what it is (rule 708.2a: a face-down object
/// has no name); an ability's on the stack is its source's; its id ("#12")
/// when the state no longer knows it.
pub(crate) fn object_name(state: &GameState, id: ObjectId) -> String {
    let Some(o) = state
        .object(id)
        .or_else(|| state.last_known.get(&id).map(|o| &**o))
    else {
        // Rule 113.1c: an ability on the stack is an object, not a card's.
        let ability = state.stack.iter().find(|e| e.ability_id == Some(id));
        return ability.map_or_else(|| id.to_string(), |e| super::stack::ability_label(state, e));
    };
    match (o.face_down, &o.face_down_as, o.zone) {
        (true, Some(_), crate::zone::Zone::Stack) => tr!("view-face-down-spell"),
        (true, Some(k), _) if k.is_land() => tr!("view-face-down-land"),
        (true, Some(_), _) => tr!("view-face-down-creature"),
        (true, None, _) => tr!("view-face-down-card"),
        // Rule 114.3: an emblem has no name, so it goes by what made it.
        (false, _, _) if o.is_nameless_emblem() => match &o.origin {
            Some(by) => tr!(
                "effects-label-emblem-from",
                source = i18n::card_name(&by.name)
            ),
            None => tr!("effects-label-emblem"),
        },
        (false, _, _) => i18n::card_name(&o.card.name),
    }
}

/// Rules 708.2a / 702.37a / 702.168a / 701.40a / 701.58a: what a
/// face-down permanent of this kind is ("a face-down 2/2 creature with
/// ward {2}, disguise").
fn face_down_words(kind: FaceDown) -> String {
    let (power, toughness, artifact, subtype) = match kind {
        FaceDown::Land { land_type } => {
            return tr!(
                "view-face-down-land-type",
                land = i18n::Arg::subtype(land_type.name())
            );
        }
        FaceDown::Stated {
            power,
            toughness,
            artifact,
            subtype,
        } => (power, toughness, artifact, subtype),
        FaceDown::NotedSpell { power, toughness } => (power, toughness, false, None),
        FaceDown::Morph
        | FaceDown::Disguise
        | FaceDown::Manifest
        | FaceDown::Cloak
        | FaceDown::UntilItActs => (2, 2, false, None),
    };
    let how = match kind {
        FaceDown::Morph => tr!("view-face-down-how-morph"),
        FaceDown::Disguise => tr!("view-face-down-how-disguise"),
        FaceDown::Manifest => tr!("view-face-down-how-manifest"),
        FaceDown::Cloak => tr!("view-face-down-how-cloak"),
        FaceDown::UntilItActs
        | FaceDown::Stated { .. }
        | FaceDown::NotedSpell { .. }
        | FaceDown::Land { .. } => {
            tr!("view-face-down-how-stated")
        }
    };
    let artifact = if artifact { "yes" } else { "no" };
    if kind.has_ward() {
        tr!(
            "view-face-down-ward",
            power = power,
            toughness = toughness,
            artifact = artifact,
            cost = "{2}",
            how = how
        )
    } else if let Some(t) = subtype {
        tr!(
            "view-face-down-subtype",
            power = power,
            toughness = toughness,
            artifact = artifact,
            kind = i18n::subtype(t.as_str()),
            how = how
        )
    } else {
        tr!(
            "view-face-down",
            power = power,
            toughness = toughness,
            artifact = artifact,
            how = how
        )
    }
}

/// Rule 205.1: an object's type line as a card prints it: supertypes, types,
/// and subtypes after a dash.
fn type_line(chars: &CardDefinition) -> String {
    let types: Vec<String> = chars
        .supertypes
        .iter()
        .map(|t| format!("{t:?}"))
        .chain(chars.types.iter().map(|t| format!("{t:?}")))
        .collect();
    let mut line = types.join(" ");
    if !chars.subtypes.is_empty() {
        line = format!("{line} — {}", chars.subtypes.join(" "));
    }
    i18n::type_line(&line)
}

/// `board_view`, with the words about players (a battle's protector, a
/// chosen player) for `viewer`.
pub fn board_view_for(state: &GameState, viewer: Option<PlayerId>) -> BTreeMap<u32, PermanentView> {
    let _layers = state.layer_session();
    // Rule 702.22c: the attacking bands, in the order of their creatures.
    let mut bands: Vec<Vec<ObjectId>> = vec![];
    for &id in &state.battlefield {
        let mut band = crate::mechanics::banding::band_mates(state, id);
        if !band.is_empty() && !bands.iter().any(|b| b.contains(&id)) {
            band.push(id);
            bands.push(band);
        }
    }
    state
        .battlefield
        .iter()
        .filter_map(|&id| {
            let chars = state.characteristics_arc(id)?;
            let keyword_abilities: Vec<&Ability> = chars
                .abilities
                .iter()
                .filter(|a| matches!(a, Ability::Keyword(_)))
                .collect();
            let keywords: Vec<Keyword> = keyword_abilities
                .iter()
                .filter_map(|a| match a {
                    Ability::Keyword(k) => Some(*k),
                    _ => None,
                })
                .collect();
            let keyword_names = keyword_names(&chars);
            let obj = state.object(id);
            let mut temporary = temporary_effects(state, id, viewer);
            let gained = obj
                .filter(|o| !o.face_down)
                .map(|o| gained(state, o, &chars, &temporary))
                .unwrap_or_default();
            // What has changed is said there.
            if !gained.is_empty() {
                temporary.retain(|t| *t != tr!("view-temporary-characteristics"));
            }
            let banded_with = crate::mechanics::banding::band_mates(state, id);
            let band_label = bands.iter().position(|b| b.contains(&id)).map(|i| {
                if bands.len() == 1 {
                    tr!("view-band")
                } else {
                    tr!("view-band-number", number = i + 1)
                }
            });
            let band_detail = (!banded_with.is_empty()).then(|| {
                let names: Vec<String> =
                    banded_with.iter().map(|m| object_name(state, *m)).collect();
                tr!("view-in-a-band", creatures = and_list(&names))
            });
            Some((
                id.0,
                PermanentView {
                    id,
                    name: i18n::card_name(&chars.name),
                    type_line: type_line(&chars),
                    power: state.power(id),
                    toughness: state.toughness(id),
                    types: chars.types.clone(),
                    subtypes: chars.subtypes.clone(),
                    subtype_names: chars.subtypes.iter().map(|t| i18n::subtype(t)).collect(),
                    keywords,
                    temporary,
                    gained,
                    defense: chars
                        .has_type(CardType::Battle)
                        .then(|| crate::mechanics::battle::defense(state, id)),
                    protector: state.object(id).and_then(|o| o.protector),
                    designations: obj.map(designations).unwrap_or_default(),
                    keyword_names,
                    counters: obj.map(counters_on).unwrap_or_default(),
                    summoning_sick: chars.is_creature()
                        && !crate::engine::status::can_tap_creature(state, id),
                    face_down: obj.filter(|o| o.face_down).map(|o| match &o.face_down_as {
                        Some(kind) => face_down_words(*kind),
                        None => tr!("view-face-down-card"),
                    }),
                    flipped: obj
                        .is_some_and(|o| o.flipped && !o.face_down && o.card.flip.is_some()),
                    chosen: obj
                        .map(|o| {
                            let mut c = chosen(o);
                            if let Some(p) = o.chosen_player {
                                c.push(tr!(
                                    "view-chosen-player",
                                    player = player_words(state, viewer, p)
                                ));
                            } else if o.player_chosen_secretly_by.is_some() {
                                c.push(tr!("view-chosen-player-hidden"));
                            }
                            // Rule 614.12a: "each player chooses [A] or [B]".
                            if !o.words_chosen.is_empty()
                                && let Some((a, b)) = super::decision_words::anchor_words(&o.card)
                            {
                                c.extend(o.words_chosen.iter().map(|(p, word)| {
                                    tr!(
                                        "view-chosen-word",
                                        player = player_words(state, viewer, *p),
                                        word = Arg::card_text(if *word == 0 { &a } else { &b })
                                    )
                                }));
                            }
                            c
                        })
                        .unwrap_or_default(),
                    protector_label: obj
                        .and_then(|o| o.protector)
                        .map(|p| tr!("view-protected-by", player = player_words(state, viewer, p))),
                    attacks: obj.and_then(|o| match o.attacking {
                        Some(crate::object::AttackTarget::Planeswalker(t))
                        | Some(crate::object::AttackTarget::Battle(t)) => {
                            Some(tr!("view-attacks", name = object_name(state, t)))
                        }
                        Some(
                            crate::object::AttackTarget::Player(_)
                            | crate::object::AttackTarget::Nothing { .. },
                        )
                        | None => None,
                    }),
                    banded_with,
                    band_label,
                    band_detail,
                    melded: state
                        .object(id)
                        .map(|o| represented_by(state, o, viewer))
                        .unwrap_or_default(),
                },
            ))
        })
        .collect()
}

/// `PermanentView::melded`.
fn represented_by(
    state: &GameState,
    o: &crate::object::GameObject,
    viewer: Option<PlayerId>,
) -> Vec<crate::card::OracleId> {
    // Rule 708.5: a face-down card, by who may look at it.
    let looks = viewer.is_none_or(|v| state.may_look_under(o, v));
    let mut cards = o.representing();
    // It looks like its topmost card, unless it's a copy of something.
    if o.merged.is_some() && o.original_card.is_none() && o.face_down_as.is_none() {
        cards.remove(0);
    }
    cards
        .into_iter()
        .filter(|(_, face_down)| looks || !face_down)
        .filter_map(|(c, _)| c.oracle_id.clone())
        .collect()
}

/// The turn's current step and phase in words, and its phases in order
/// (`turn_view`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct TurnView {
    pub step: Step,
    /// The step (or main phase) as rules text names it ("upkeep step",
    /// "precombat main phase", "first-strike combat damage step").
    pub step_name: String,
    /// The step's short label, for a compact tracker ("Upkeep", "Main 1",
    /// "Attack", "1st Strike").
    #[serde(default)]
    pub step_label: String,
    /// Rule 500.1: the phase it's part of ("beginning phase", "combat
    /// phase").
    pub phase_name: String,
    /// The turn's phases: those it has had, the current one and those to
    /// come, additional ones included (rules 500.8-500.11), in order.
    #[serde(default)]
    pub phases: Vec<PhaseView>,
    /// Rule 500.7: the players whose extra turns come after this one, the
    /// next first.
    #[serde(default)]
    pub extra_turns: Vec<PlayerId>,
    /// Rule 500.7: "Extra turn next: you, then 1 more" (for the viewer).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_turns_label: Option<String>,
    /// What's been added to the rest of the turn, in a few words: "+1
    /// combat", "extra turn next".
    #[serde(default)]
    pub marks: Vec<String>,
    /// The phase after the current one, when there's one this turn: where
    /// passing with an empty stack goes.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next: Option<NextPhase>,
    /// Rule 732.1: whether it's day or night; `None` while it's neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_night: Option<crate::mechanics::day_night::DayNight>,
    /// "Day" / "Night", for the client to show; `None` while it's neither.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_night_label: Option<String>,
    /// The game-long designations players have, for the client to show by
    /// each player: the city's blessing (rule 702.131c), an enduring story
    /// (702.195b). In player order, each player's in that order.
    #[serde(default)]
    pub player_designations: Vec<PlayerDesignationView>,
    /// The counters players have (rule 122.1: poison, 122.1f; energy,
    /// 107.14), for the client to show by each player: in player order,
    /// each player's kinds in order, only kinds they have.
    #[serde(default)]
    pub player_counters: Vec<PlayerCounterView>,
    /// The counters on objects outside the battlefield (rule 122.1: a
    /// suspended card's time counters, 702.62a; counters that remain on a
    /// card as it changes zones), for the client to show on each: in
    /// graveyards, in exile, on the stack and in the command zone, only
    /// those with any. A permanent's are in its `PermanentView`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub card_counters: Vec<CardCountersView>,
    /// Rule 724: the players another player controls now, who makes their
    /// choices and decisions.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub controlled_players: Vec<ControlledPlayerView>,
}

/// A player another player controls (`TurnView::controlled_players`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct ControlledPlayerView {
    pub player: PlayerId,
    /// Who makes their choices (`GameState::decides_for`).
    pub decided_by: PlayerId,
    /// "You make your opponent's decisions" (for the viewer).
    pub label: String,
}

/// A kind of counter a player has, with how many
/// (`TurnView::player_counters`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PlayerCounterView {
    pub player: PlayerId,
    /// The kind in words ("poison", "energy").
    pub label: String,
    pub count: u32,
}

/// The counters on an object outside the battlefield
/// (`TurnView::card_counters`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct CardCountersView {
    pub id: ObjectId,
    pub counters: Vec<CounterView>,
}

/// A designation a player has for the rest of the game
/// (`TurnView::player_designations`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PlayerDesignationView {
    pub player: PlayerId,
    /// "City's blessing", "Enduring story".
    pub label: String,
}

/// The phase after the current one (`TurnView::next`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct NextPhase {
    pub kind: PhaseKind,
    /// The step it begins with.
    pub first: Step,
    /// Its short label ("Combat", "Main 2", "End").
    pub label: String,
}

/// Rule 500.1: the kinds of phase.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum PhaseKind {
    Beginning,
    Main,
    Combat,
    Ending,
}

/// Whether a phase has passed, is the current one, or is still to come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub enum PhaseWhen {
    Past,
    Now,
    Next,
}

/// One phase of the turn (`TurnView::phases`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct PhaseView {
    pub kind: PhaseKind,
    /// The step it begins with (a main phase's own step tells the two
    /// apart).
    pub first: Step,
    /// Its short label: "Beginning", "Main 1", "Combat", "End"; for a
    /// phase of one step, that step's ("Upkeep").
    pub label: String,
    /// What it is as an additional phase or step, in words ("additional
    /// combat phase", "additional upkeep step", "additional main phase").
    pub added_name: String,
    pub steps: Vec<StepView>,
    /// Rules 500.8 / 500.10 / 500.11: an additional phase (or, for one that
    /// has passed, the second or later of its kind this turn).
    pub added: bool,
    /// Rules 500.10 / 500.11: a phase of one step only, added for it.
    pub lone: bool,
    pub when: PhaseWhen,
}

/// One step of a phase (`PhaseView::steps`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct StepView {
    pub step: Step,
    /// Its short label ("Untap", "Main 1", "Attack").
    pub label: String,
    /// As rules text names it ("untap step").
    pub name: String,
    /// It's the current step.
    pub now: bool,
    /// Rule 500.9: a step added to the phase.
    pub added: bool,
}

/// A step's short label, for a compact tracker.
fn step_label(step: Step) -> String {
    match step {
        Step::Untap => tr!("step-label-untap"),
        Step::Upkeep => tr!("step-label-upkeep"),
        Step::Draw => tr!("step-label-draw"),
        Step::PrecombatMain => tr!("step-label-precombat-main"),
        Step::BeginningOfCombat => tr!("step-label-beginning-of-combat"),
        Step::DeclareAttackers => tr!("step-label-declare-attackers"),
        Step::DeclareBlockers => tr!("step-label-declare-blockers"),
        Step::FirstStrikeCombatDamage => tr!("step-label-first-strike-combat-damage"),
        Step::CombatDamage => tr!("step-label-combat-damage"),
        Step::EndOfCombat => tr!("step-label-end-of-combat"),
        Step::PostcombatMain => tr!("step-label-postcombat-main"),
        Step::End => tr!("step-label-end"),
        Step::Cleanup => tr!("step-label-cleanup"),
    }
}

/// Rule 500.1: the kind of phase `step` is in.
fn kind_of(step: Step) -> PhaseKind {
    match step {
        Step::Untap | Step::Upkeep | Step::Draw => PhaseKind::Beginning,
        Step::PrecombatMain | Step::PostcombatMain => PhaseKind::Main,
        Step::BeginningOfCombat
        | Step::DeclareAttackers
        | Step::DeclareBlockers
        | Step::FirstStrikeCombatDamage
        | Step::CombatDamage
        | Step::EndOfCombat => PhaseKind::Combat,
        Step::End | Step::Cleanup => PhaseKind::Ending,
    }
}

/// Rules 501.1 / 506.1 / 512.1: the steps of the phase beginning with
/// `first` (a main phase is its own step).
fn steps_of(first: Step) -> Vec<Step> {
    match kind_of(first) {
        PhaseKind::Beginning => vec![Step::Untap, Step::Upkeep, Step::Draw],
        PhaseKind::Main => vec![first],
        PhaseKind::Combat => vec![
            Step::BeginningOfCombat,
            Step::DeclareAttackers,
            Step::DeclareBlockers,
            Step::FirstStrikeCombatDamage,
            Step::CombatDamage,
            Step::EndOfCombat,
        ],
        PhaseKind::Ending => vec![Step::End, Step::Cleanup],
    }
}

/// Rule 500.1: a turn's phases without additional ones, by the step each
/// begins with.
const NORMAL: [Step; 5] = [
    Step::Untap,
    Step::PrecombatMain,
    Step::BeginningOfCombat,
    Step::PostcombatMain,
    Step::End,
];

fn step_view(step: Step, now: bool, added: bool) -> StepView {
    StepView {
        step,
        label: step_label(step),
        name: step.to_string(),
        now,
        added,
    }
}

fn phase_view(first: Step, when: PhaseWhen, added: bool, lone: bool) -> PhaseView {
    let steps = if lone {
        vec![step_view(first, false, false)]
    } else {
        steps_of(first)
            .into_iter()
            .map(|s| step_view(s, false, false))
            .collect()
    };
    PhaseView {
        kind: kind_of(first),
        first,
        label: String::new(),
        added_name: String::new(),
        steps,
        added,
        lone,
        when,
    }
}

/// The steps that began this turn, in order (its `StepBegan` events).
fn steps_begun(state: &GameState) -> Vec<Step> {
    state
        .history
        .this_turn
        .of(crate::event::EventKind::StepBegan)
        .filter_map(|(_, e)| match e {
            crate::event::GameEvent::StepBegan { step, .. } => Some(*step),
            _ => None,
        })
        .collect()
}

/// The turn's phases: those it has had (from the steps whose beginning is
/// recorded), the current one, and those to come (rules 500.8-500.11: the
/// most recently added first, then the turn goes on as it would have).
fn turn_phases(state: &GameState) -> Vec<PhaseView> {
    let t = &state.turn;
    let now = t.step;
    let mut begun = steps_begun(state);
    let same_phase = |last: Step| {
        if kind_of(last) == PhaseKind::Main {
            last == now
        } else {
            kind_of(last) == kind_of(now)
        }
    };
    if !begun.last().is_some_and(|l| same_phase(*l)) {
        begun.clear();
    }
    let mut past: Vec<PhaseView> = vec![];
    // Rule 510.4: whether each phase of `past` had a first-strike combat
    // damage step.
    let mut first_strike_began: Vec<bool> = vec![];
    for st in begun {
        if let Some(prev) = past.last()
            && !st.begins_phase()
            && kind_of(st) == prev.kind
        {
            if st == Step::FirstStrikeCombatDamage
                && let Some(f) = first_strike_began.last_mut()
            {
                *f = true;
            }
            continue;
        }
        first_strike_began.push(st == Step::FirstStrikeCombatDamage);
        // A step that doesn't begin its phase, after a phase of another
        // kind: a phase added for it (rules 500.10, 500.11).
        let lone = !past.is_empty() && !st.begins_phase();
        let first = if lone || kind_of(st) == PhaseKind::Main {
            st
        } else {
            steps_of(st)[0]
        };
        past.push(phase_view(first, PhaseWhen::Past, false, lone));
    }
    if past.is_empty() {
        let lone = t.lone_step_phase;
        let first = if lone || kind_of(now) == PhaseKind::Main {
            now
        } else {
            steps_of(now)[0]
        };
        past.push(phase_view(first, PhaseWhen::Past, false, lone));
        first_strike_began.push(false);
    }
    let start_at = NORMAL.iter().position(|s| *s == past[0].first).unwrap_or(0);
    let mut phases: Vec<PhaseView> = NORMAL[..start_at]
        .iter()
        .map(|f| phase_view(*f, PhaseWhen::Past, false, false))
        .collect();
    phases.extend(past);
    // Rules 506.1 / 510.4: a combat phase has a first-strike combat damage
    // step only if a creature in combat has first strike or double strike
    // as the declare blockers step ends. A phase lists it when it had one
    // (the step began), or, for the current combat before damage, when
    // creatures in combat would give it one now; never a phase to come.
    let mut first_strike: Vec<bool> = vec![false; start_at];
    first_strike.extend(first_strike_began);
    if let Some(f) = first_strike.last_mut() {
        *f |= now == Step::FirstStrikeCombatDamage
            || (matches!(
                now,
                Step::BeginningOfCombat | Step::DeclareAttackers | Step::DeclareBlockers
            ) && crate::engine::combat::any_first_strikers(state));
    }
    // The current phase: its steps, the current one lit, and after it the
    // steps added to it (rule 500.9: the most recently added first).
    let cur = phases.last_mut().expect("a phase");
    cur.when = PhaseWhen::Now;
    if t.lone_step_phase {
        cur.lone = true;
        cur.steps = vec![step_view(now, true, false)];
    } else {
        let all = steps_of(cur.first);
        let added: Vec<StepView> = t
            .extra_steps
            .iter()
            .rev()
            .map(|s| step_view(*s, false, true))
            .collect();
        cur.steps = match all.iter().position(|s| *s == now) {
            None => std::iter::once(step_view(now, true, false))
                .chain(added)
                .collect(),
            Some(at) => all[..at]
                .iter()
                .map(|s| step_view(*s, false, false))
                .chain(std::iter::once(step_view(now, true, false)))
                .chain(added)
                .chain(all[at + 1..].iter().map(|s| step_view(*s, false, false)))
                .collect(),
        };
    }
    let mut pending = t.phases_after.clone();
    let mut combats = t.extra_combat_phases;
    let mut at = (cur.first, cur.lone);
    // The first step of the phase after one: an added one if any, else
    // `then`; the bottom of `pending` is where the turn goes on.
    let next_or = |then: Option<Step>, pending: &mut Vec<Step>| -> Option<(Step, bool)> {
        if let Some(p) = pending.pop() {
            let added = !pending.is_empty();
            return Some((p, added));
        }
        then.map(|s| (s, false))
    };
    for _ in 0..24 {
        let next = if at.1 {
            next_or(
                Some(at.0.after_phase().unwrap_or(Step::Cleanup)),
                &mut pending,
            )
        } else if matches!(kind_of(at.0), PhaseKind::Combat | PhaseKind::Main) && combats > 0 {
            // Rule 500.8: an additional combat phase directly after this one
            // (a main phase's, created during it, before its other added
            // phases).
            combats -= 1;
            Some((Step::BeginningOfCombat, true))
        } else if kind_of(at.0) == PhaseKind::Ending {
            None
        } else {
            next_or(at.0.after_phase(), &mut pending)
        };
        let Some((first, added)) = next else { break };
        let lone = !first.begins_phase();
        phases.push(phase_view(first, PhaseWhen::Next, added || lone, lone));
        at = (first, lone);
        if kind_of(first) == PhaseKind::Ending && !lone {
            break;
        }
    }
    for (i, p) in phases.iter_mut().enumerate() {
        if p.kind == PhaseKind::Combat && !p.lone && !first_strike.get(i).copied().unwrap_or(false)
        {
            p.steps
                .retain(|s| s.step != Step::FirstStrikeCombatDamage || s.now || s.added);
        }
    }
    // A phase that has passed (or is now) and is the second of its kind
    // this turn was an additional one.
    let mut seen: Vec<(bool, Step)> = vec![];
    for p in &mut phases {
        let key = (p.lone, p.first);
        let n = seen.iter().filter(|k| **k == key).count() + 1;
        seen.push(key);
        if p.when != PhaseWhen::Next && (n > 1 || p.lone) {
            p.added = true;
        }
    }
    // Labels: main phases numbered in order.
    let mut mains = 0;
    for p in &mut phases {
        let (label, added_name) = match p.kind {
            PhaseKind::Main => {
                mains += 1;
                (
                    tr!("phase-label-main", number = mains),
                    tr!("added-main-phase"),
                )
            }
            _ if p.lone => (
                step_label(p.first),
                tr!("added-step", step = p.first.to_string()),
            ),
            PhaseKind::Beginning => (tr!("phase-label-beginning"), tr!("added-beginning-phase")),
            PhaseKind::Combat => (tr!("phase-label-combat"), tr!("added-combat-phase")),
            PhaseKind::Ending => (tr!("phase-label-ending"), tr!("added-ending-phase")),
        };
        if p.kind == PhaseKind::Main {
            for s in &mut p.steps {
                s.label = label.clone();
            }
        }
        p.label = label;
        p.added_name = added_name;
    }
    phases
}

/// The current step and phase in words, and the turn's phases.
pub fn turn_view(state: &GameState) -> TurnView {
    turn_view_for(state, None)
}

/// `turn_view`, with the words about players (whose extra turn comes) for
/// `viewer`.
pub fn turn_view_for(state: &GameState, viewer: Option<PlayerId>) -> TurnView {
    let step = state.turn.step;
    let phases = turn_phases(state);
    let extra_turns: Vec<PlayerId> = state
        .turn
        .extra_turns
        .iter()
        .rev()
        .map(|t| t.player)
        .collect();
    let extra_turns_label = extra_turns.first().map(|p| {
        tr!(
            "turn-extra-turn-next",
            player = player_words(state, viewer, *p),
            more = extra_turns.len() - 1,
        )
    });
    let combats = phases
        .iter()
        .filter(|p| p.when == PhaseWhen::Next && p.added && p.kind == PhaseKind::Combat)
        .count();
    let mut marks = vec![];
    if combats > 0 {
        marks.push(tr!("turn-mark-combats", count = combats));
    }
    if !extra_turns.is_empty() {
        marks.push(tr!("turn-mark-extra-turn"));
    }
    let now_at = phases.iter().position(|p| p.when == PhaseWhen::Now);
    let next = now_at.and_then(|i| phases.get(i + 1)).map(|p| NextPhase {
        kind: p.kind,
        first: p.first,
        label: p.label.clone(),
    });
    let step_label = phases
        .iter()
        .find(|p| p.when == PhaseWhen::Now)
        .and_then(|p| p.steps.iter().find(|s| s.now))
        .map_or_else(|| step_label(step), |s| s.label.clone());
    TurnView {
        step,
        step_name: step.to_string(),
        step_label,
        phase_name: super::describe::phase_name(step),
        phases,
        extra_turns,
        extra_turns_label,
        marks,
        next,
        day_night: state.day_night,
        // Rule 732.1.
        day_night_label: state.day_night.map(|dn| match dn {
            crate::mechanics::day_night::DayNight::Day => tr!("turn-day"),
            crate::mechanics::day_night::DayNight::Night => tr!("turn-night"),
        }),
        player_designations: state
            .players
            .iter()
            .flat_map(|p| {
                // Rules 702.131c / 702.195b.
                let blessing = p.citys_blessing.then(|| tr!("turn-citys-blessing"));
                let story = p.enduring_story.then(|| tr!("turn-enduring-story"));
                // Rule 726.1.
                let monarch = (state.monarch == Some(p.id)).then(|| tr!("turn-monarch"));
                // Rule 727.1.
                let initiative = (state.initiative == Some(p.id)).then(|| tr!("turn-initiative"));
                [blessing, story, monarch, initiative]
                    .into_iter()
                    .flatten()
                    .map(|label| PlayerDesignationView {
                        player: p.id,
                        label,
                    })
            })
            .collect(),
        // Rule 122.1.
        player_counters: state
            .players
            .iter()
            .flat_map(|p| {
                p.counters
                    .iter()
                    .filter(|(_, n)| **n > 0)
                    .map(|(k, n)| PlayerCounterView {
                        player: p.id,
                        label: super::describe::counter_name(k),
                        count: *n,
                    })
            })
            .collect(),
        // Rule 122.1; the zones every player sees (400.2).
        card_counters: state
            .objects
            .iter()
            .filter(|(_, o)| {
                use crate::zone::Zone;
                matches!(
                    o.zone,
                    Zone::Graveyard(_) | Zone::Exile | Zone::Stack | Zone::Command
                )
            })
            .map(|(&id, o)| CardCountersView {
                id,
                counters: counters_on(o),
            })
            .filter(|v| !v.counters.is_empty())
            .collect(),
        controlled_players: state
            .players_in_game()
            .map(|player| (player, state.decides_for(player)))
            .filter(|(player, by)| player != by)
            .map(|(player, decided_by)| ControlledPlayerView {
                player,
                decided_by,
                label: capitalized(&tr!(
                    "turn-controlled-player",
                    person = person(viewer, decided_by),
                    by = player_words(state, viewer, decided_by),
                    whose = possessive(state, viewer, player),
                )),
            })
            .collect(),
    }
}

/// The choices made for `o` a client shows (`PermanentView::chosen`).
fn chosen(o: &crate::object::GameObject) -> Vec<String> {
    let mut out = vec![];
    // Rule 607.2d: a secret choice is named only where the state shows it
    // (`GameState::view_for` blanks it for the other players).
    let secretly = if o.chosen_secretly_by.is_some() {
        "yes"
    } else {
        "no"
    };
    // A land type (205.3i) or planeswalker type (205.3j) is kept there too.
    let other = |t: &String| tr!("view-chosen-type", kind = i18n::subtype(t));
    if let Some(t) = &o.chosen_creature_type {
        out.push(if crate::subtypes::creature_type_named(t).is_some() {
            tr!(
                "view-chosen-creature-type",
                kind = i18n::subtype(t),
                secretly = secretly
            )
        } else {
            other(t)
        });
    } else if o.chosen_secretly_by.is_some() {
        out.push(tr!("view-chosen-creature-type-hidden"));
    }
    // "Choose two basic land types", "choose two colors": both.
    out.extend(o.second_chosen_type.as_ref().map(other));
    for c in [o.chosen_color, o.second_chosen_color]
        .into_iter()
        .flatten()
    {
        out.push(tr!("view-chosen-color", color = c.to_string()));
    }
    // The earlier names, while an ability may still say "a name chosen for
    // this".
    let mut all = false;
    crate::walk::each_predicate(&mut o.card.abilities.to_vec(), &mut |p| {
        all |= *p == Predicate::Source(SourceRelation::AnyNameChosen);
    });
    let earlier = if all {
        &o.earlier_chosen_names[..]
    } else {
        &[]
    };
    for n in earlier
        .iter()
        .chain(&o.chosen_name)
        .chain(&o.second_chosen_name)
    {
        out.push(tr!("view-chosen-name", name = Arg::name(n)));
    }
    // Rule 207.5.
    if !o.card.circled_colors.is_empty() {
        let colors: Vec<String> = o
            .card
            .circled_colors
            .iter()
            .map(|c| c.to_string())
            .collect();
        out.push(tr!("view-circled-colors", colors = and_list(&colors)));
    }
    // Rules 607.2d / 614.12c: the abilities or the anchor word chosen.
    if let Some(i) = o.chosen_anchor {
        if let Some(options) = o.card.abilities_to_choose() {
            out.extend(options.get(i).map(|abilities| {
                tr!(
                    "view-chosen-abilities",
                    abilities = super::decision_words::chosen_abilities(abilities)
                )
            }));
        } else if let Some((first, second)) = super::decision_words::anchor_words(&o.card) {
            let word = if i == 0 { first } else { second };
            out.push(tr!("view-chosen-anchor-word", word = Arg::card_text(word)));
        }
    }
    if let Some(t) = o.chosen_card_type {
        out.push(tr!("view-chosen-card-type", kind = card_type_name(t, 1)));
    }
    if let Some(n) = o.chosen_number {
        out.push(tr!("view-chosen-number", number = n));
    }
    // Rule 607.2e.
    if !o.noted_types.is_empty() {
        let kinds: Vec<String> = o.noted_types.iter().map(|t| i18n::subtype(t)).collect();
        out.push(tr!("view-noted-creature-types", kinds = and_list(&kinds)));
    }
    // Rule 706.8a.
    if !o.stored_results.is_empty() {
        let mut values: Vec<i32> = o.stored_results.iter().map(|r| r.value).collect();
        values.sort();
        let values: Vec<String> = values.iter().map(|n| n.to_string()).collect();
        out.push(tr!("view-stored-results", results = values.join(", ")));
    }
    if let Some(d) = o.chosen_direction {
        out.push(tr!("view-chosen-direction", direction = d.key()));
    }
    out
}

/// A card's or permanent's keywords in words
/// (`PermanentView::keyword_names`).
fn keyword_names(chars: &CardDefinition) -> Vec<String> {
    let plain = chars.abilities.iter().filter_map(|a| match a {
        Ability::Keyword(k) => Some(keyword_name(k)),
        _ => None,
    });
    let of_a_quality = chars.abilities.iter().filter_map(|a| match a {
        Ability::Landwalk(_) | Ability::BandsWithOther(_) => Some(describe_ability(a)),
        _ => None,
    });
    plain.chain(of_a_quality).collect()
}

/// What `o` is or has now that its card doesn't show
/// (`PermanentView::gained`): `chars` against the card as it's printed.
fn gained(
    state: &GameState,
    o: &crate::object::GameObject,
    chars: &CardDefinition,
    temporary: &[String],
) -> Vec<String> {
    // A copy may be copied with changes ("except it isn't legendary"), which
    // the picture of what it copies doesn't show either. The table has a
    // card's front face alone.
    let printed = (o.card.oracle_id.as_ref())
        .and_then(|id| state.card_table.get(id))
        .filter(|c| c.name == o.card.name)
        .map_or(&*o.card, |c| &**c);
    let mut out: Vec<String> = vec![];
    for t in &chars.supertypes {
        if !printed.supertypes.contains(t) {
            out.push(supertype_name(*t));
        }
    }
    // The only one whose loss changes how it's played by itself (704.5j).
    if printed.supertypes.contains(&Supertype::Legendary)
        && !chars.supertypes.contains(&Supertype::Legendary)
    {
        out.push(tr!("view-gained-not-legendary"));
    }
    for t in &chars.types {
        if !printed.types.contains(t) {
            out.push(card_type_name(*t, 1));
        }
    }
    let changeling = |c: &CardDefinition| {
        c.all_creature_types || c.abilities.contains(&Ability::Keyword(Keyword::Changeling))
    };
    if changeling(chars) && !changeling(printed) {
        out.push(tr!("view-gained-every-creature-type"));
    }
    for t in &chars.subtypes {
        if !printed.subtypes.contains(t) {
            out.push(i18n::subtype(t));
        }
    }
    for c in &chars.colors {
        if !printed.colors.contains(c) {
            out.push(c.to_string());
        }
    }
    if chars.colors.is_empty() && !printed.colors.is_empty() {
        out.push(tr!("color-colorless"));
    }
    if chars.abilities.is_empty() && !printed.abilities.is_empty() {
        out.push(tr!("view-gained-no-abilities"));
    }
    let had = keyword_names(printed);
    for k in keyword_names(chars) {
        if !had.contains(&k) && !temporary.contains(&k) && !out.contains(&k) {
            out.push(k);
        }
    }
    out
}

/// The designations of `o` a client shows (`PermanentView::designations`).
fn designations(o: &crate::object::GameObject) -> Vec<String> {
    let mut out = vec![];
    // Rule 720.3b.
    if o.solved {
        out.push(tr!("view-designation-solved"));
    }
    // Rule 701.60b.
    if o.suspected {
        out.push(tr!("view-designation-suspected"));
    }
    // Rule 702.158b.
    if let Some(sector) = o.sector {
        out.push(tr!("view-designation-sector", sector = sector.key()));
    }
    // Rule 702.112b.
    if o.renowned {
        out.push(tr!("view-designation-renowned"));
    }
    // Rule 701.37b.
    if o.monstrous {
        out.push(tr!("view-designation-monstrous"));
    }
    // Rule 701.54b.
    if o.ring_bearer_of.is_some() {
        out.push(tr!("view-designation-ring-bearer"));
    }
    // Rule 701.64b.
    if o.harnessed {
        out.push(tr!("view-designation-harnessed"));
    }
    // Rule 702.171b.
    if o.saddled {
        out.push(tr!("view-designation-saddled"));
    }
    // Rule 723.3a.
    if o.prepared.is_some() {
        out.push(tr!("view-designation-prepared"));
    }
    out
}

/// A card as a search bar sees it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct CardSummary {
    pub oracle_id: String,
    /// Its name.
    pub name: String,
    pub mana_cost: String,
    pub types: Vec<CardType>,
    /// Its subtypes as the rules name them (English, the data's);
    /// `subtype_names` has them in words.
    pub subtypes: Vec<String>,
    /// Its subtypes as shown, in the order of `subtypes`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub subtype_names: Vec<String>,
    pub supertypes: Vec<Supertype>,
    pub power: Option<i32>,
    pub toughness: Option<i32>,
    pub loyalty: Option<u32>,
    /// Rule 310.4a: a battle's printed defense.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub defense: Option<u32>,
    /// One line per ability, for display.
    pub abilities: Vec<String>,
    /// Rule 712.1: a double-faced card's back face (whose own `back_face`
    /// is `None`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub back_face: Option<Box<CardSummary>>,
    /// Rule 710.1b: a flip card's bottom half.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flips_into: Option<Box<CardSummary>>,
}

/// `def`'s summary.
pub fn card_summary(def: &CardDefinition) -> CardSummary {
    CardSummary {
        oracle_id: def
            .oracle_id
            .as_ref()
            .map(|i| i.to_string())
            .unwrap_or_default(),
        name: i18n::card_name(&def.name),
        mana_cost: def
            .mana_cost
            .as_ref()
            .map(|c| c.to_string())
            .unwrap_or_default(),
        types: def.types.clone(),
        subtypes: def.subtypes.clone(),
        subtype_names: def.subtypes.iter().map(|t| i18n::subtype(t)).collect(),
        supertypes: def.supertypes.clone(),
        power: def.power,
        toughness: def.toughness,
        loyalty: def.loyalty,
        defense: def.defense,
        abilities: def.abilities.iter().map(describe_ability).collect(),
        back_face: def
            .double_faced
            .as_ref()
            .filter(|d| !d.back)
            .map(|d| Box::new(card_summary(&d.other_face))),
        flips_into: def
            .flip
            .as_ref()
            .filter(|f| !f.flipped)
            .map(|f| Box::new(card_summary(&f.other_half))),
    }
}

/// A player a restriction names (`Who`, relative to the restriction's
/// controller `controller`), in words for `viewer`.
fn who_words(
    state: &GameState,
    viewer: Option<PlayerId>,
    who: &Who,
    controller: Option<PlayerId>,
) -> String {
    match (who, controller) {
        (Who::Player(p), _) => player_words(state, viewer, *p),
        (Who::You, Some(p)) => player_words(state, viewer, p),
        (Who::Opponent, Some(c)) => {
            let opponents: Vec<PlayerId> = state
                .players
                .iter()
                .map(|p| p.id)
                .filter(|p| *p != c)
                .collect();
            match opponents.as_slice() {
                [only] => player_words(state, viewer, *only),
                _ => tr!(
                    "view-who-opponent-of",
                    player = player_words(state, viewer, c)
                ),
            }
        }
        (Who::Any, _) => tr!("view-who-any"),
        (Who::EnchantedPlayer, _) => tr!("view-who-enchanted-player"),
        (Who::You | Who::Opponent | Who::TargetPlayer(_), _) => tr!("view-who-chosen"),
    }
}

/// A restriction or requirement on a permanent (rules 508.1, 509.1), in
/// words ("can't be blocked by creatures with flying").
fn restriction_words(
    state: &GameState,
    viewer: Option<PlayerId>,
    r: &Restriction,
    controller: Option<PlayerId>,
) -> String {
    let who = |w: &Who| who_words(state, viewer, w, controller);
    match r {
        Restriction::CantBlock => tr!("view-restriction-cant-block"),
        Restriction::CantAttackOrBlock => tr!("view-restriction-cant-attack-or-block"),
        Restriction::CantBeBlocked => tr!("view-restriction-cant-be-blocked"),
        Restriction::CantBeBlockedBy(f) => tr!(
            "view-restriction-cant-be-blocked-by",
            what = describe_filter_plural(f)
        ),
        Restriction::AttacksEachCombatIfAble => tr!("view-restriction-attacks-each-combat"),
        Restriction::AllAbleToBlockDoSo => tr!("view-restriction-all-able-to-block"),
        Restriction::BlockAdditional(n) => tr!(
            "view-restriction-block-additional",
            count = super::describe::amount_arg(n)
        ),
        Restriction::DoesntUntap => tr!("view-restriction-doesnt-untap"),
        Restriction::MustBeBlockedByIfAble(f) if *f == crate::target::ObjectFilter::creature() => {
            tr!("view-restriction-must-be-blocked")
        }
        Restriction::MustBeBlockedByIfAble(f) => tr!(
            "view-restriction-must-be-blocked-by",
            blockers = super::describe::describe_filter(f)
        ),
        Restriction::MustBeBlockedByAtLeastIfAble(n) => {
            tr!("view-restriction-must-be-blocked-by-at-least", count = *n)
        }
        Restriction::MaxAttackersEachCombat(n) => {
            tr!("view-restriction-max-attackers", count = *n)
        }
        Restriction::CantAttack => tr!("view-restriction-cant-attack"),
        Restriction::CantAttackPlayer {
            who: w,
            or_planeswalkers: false,
        } => {
            tr!("view-restriction-cant-attack-player", who = who(w))
        }
        Restriction::CantAttackPlayer {
            who: w,
            or_planeswalkers: true,
        } => tr!(
            "view-restriction-cant-attack-player-or-planeswalkers",
            who = who(w)
        ),
        Restriction::CantAttackPlayerUnless(_) => {
            tr!("view-restriction-cant-attack-player-condition")
        }
        Restriction::CantAttackBattles => tr!("view-restriction-cant-attack-battles"),
        Restriction::AttacksOnlyInChosenDirection => {
            tr!("view-restriction-attacks-only-in-chosen-direction")
        }
        Restriction::CantAttackPermanent(f) => tr!(
            "view-restriction-cant-attack-permanent",
            what = describe_filter_plural(f)
        ),
        Restriction::AttacksPlayerIfAble(w) => {
            tr!("view-restriction-attacks-player", who = who(w))
        }
        Restriction::AttacksThisTurnIfAble { whom: None, .. } => {
            tr!("view-restriction-attacks-this-turn")
        }
        Restriction::AttacksThisTurnIfAble { whom: Some(w), .. } => {
            tr!("view-restriction-attacks-player-this-turn", who = who(w))
        }
        Restriction::MaxBlockers(n) => tr!("view-restriction-max-blockers", count = *n),
        Restriction::CantBlockCreatures(f) => tr!(
            "view-restriction-cant-block-creatures",
            what = describe_filter_plural(f)
        ),
        Restriction::CantPhaseOut => tr!("view-restriction-cant-phase-out"),
        Restriction::CantBecomeUntapped => tr!("view-restriction-cant-become-untapped"),
        Restriction::CantTapFor(TapCost::Crew) => tr!("view-restriction-cant-crew"),
        Restriction::CantTapFor(TapCost::Saddle) => tr!("view-restriction-cant-saddle"),
        Restriction::CantTapFor(TapCost::Teamwork) => {
            tr!("view-restriction-cant-tap-for-teamwork")
        }
        Restriction::CantTapFor(TapCost::Station) => tr!("view-restriction-cant-tap-for-station"),
        Restriction::CantBeSacrificed => tr!("view-restriction-cant-be-sacrificed"),
        Restriction::CantBeBeamedUp => tr!("view-restriction-cant-be-beamed-up"),
        Restriction::CantAttackUnlessOthersAttack { at_least, others } => tr!(
            "view-restriction-cant-attack-unless-others",
            count = *at_least,
            what = super::describe::describe_filter(others)
        ),
        Restriction::CantBlockUnlessOthersBlock { at_least, others } => tr!(
            "view-restriction-cant-block-unless-others",
            count = *at_least,
            what = super::describe::describe_filter(others)
        ),
        Restriction::AttacksOnlyAlone => tr!("view-restriction-attacks-only-alone"),
        Restriction::MinBlockers(n) => tr!("view-restriction-min-blockers", count = *n),
        Restriction::CantBeBlockedUnlessAllBlock => tr!("view-restriction-all-must-block"),
        Restriction::BlocksIfAble => tr!("view-restriction-blocks-if-able"),
        Restriction::BlocksEachIfAble(f) if *f == crate::target::ObjectFilter::creature() => {
            tr!("view-restriction-blocks-each-attacker")
        }
        Restriction::BlocksEachIfAble(_) => tr!("view-restriction-must-block"),
        Restriction::LethalDamageOnlyFromOneSource => {
            tr!("view-restriction-lethal-damage-only-from-one-source")
        }
        Restriction::CantBeRegenerated => tr!("view-restriction-cant-be-regenerated"),
        Restriction::AssignsNoCombatDamage => tr!("view-restriction-assigns-no-combat-damage"),
        Restriction::AbilitiesCantBeActivated { .. } => {
            tr!("view-restriction-abilities-cant-be-activated")
        }
        Restriction::BlockAnyNumber => tr!("view-restriction-block-any-number"),
        Restriction::CantAttackUnlessDefendingPlayer(crate::effect::Condition::AmountAtLeast {
            amount:
                crate::effect::Amount::Aggregate {
                    over: crate::effect::Objects::Matching(f),
                    what: crate::effect::Aggregate::Count,
                },
            n: 1,
        }) => {
            // "You" is the defending player: "... controls a [filter]".
            let mut controlled = f.clone();
            controlled.all.retain(|p| {
                *p != crate::target::Predicate::Controller(crate::target::ControllerFilter::You)
            });
            tr!(
                "view-restriction-cant-attack-unless-defender-controls",
                what = describe_filter_a(&controlled)
            )
        }
        // Rule 122.1f: "poisoned" is one or more poison counters.
        Restriction::CantAttackUnlessDefendingPlayer(crate::effect::Condition::AmountAtLeast {
            amount:
                crate::effect::Amount::PlayerCounters(crate::effect::PlayerRef::Controller, kind),
            n: 1,
        }) if *kind == crate::object::CounterKind::poison() => {
            tr!("view-restriction-cant-attack-unless-defender-poisoned")
        }
        Restriction::CantAttackUnlessDefendingPlayer(_) => {
            tr!("view-restriction-cant-attack-unless-defender-condition")
        }
        Restriction::AttacksIfAbleIfAnyAttacks(f) => tr!(
            "view-restriction-attacks-if-any-attacks",
            what = describe_filter_a(f)
        ),
        Restriction::AttacksPlaneswalkerIfAble(f) => tr!(
            "view-restriction-attacks-planeswalker",
            what = describe_filter_a(f)
        ),
        Restriction::CantBeTurnedFaceUp => tr!("view-restriction-cant-be-turned-face-up"),
        Restriction::Goaded => tr!("view-restriction-goaded", who = who(&Who::You)),
        Restriction::CantBecomeSuspected => tr!("view-restriction-cant-become-suspected"),
        Restriction::CantBeEquipped => tr!("view-restriction-cant-be-equipped"),
        Restriction::CantTransform => tr!("view-restriction-cant-transform"),
        Restriction::BlockAsThoughReach(f) => tr!(
            "view-restriction-block-as-though-reach",
            what = super::describe::describe_filter(f)
        ),
        Restriction::BlockAsThoughAttackersLacked(crate::ability::Evasion::Shadow) => {
            tr!("view-restriction-block-as-though-no-shadow")
        }
        Restriction::BlockAsThoughAttackersLacked(crate::ability::Evasion::Landwalk) => {
            tr!("view-restriction-block-as-though-no-landwalk")
        }
        Restriction::BlockAsThoughAttackersLacked(crate::ability::Evasion::LandwalkOf(k)) => tr!(
            "view-restriction-block-as-though-without",
            keyword = keyword_name(k)
        ),
    }
}

/// A signed number as a P/T change writes it ("+2", "-1", "+0").
fn signed(n: i32) -> String {
    format!("{n:+}")
}

/// What an effect says of a permanent without giving it an ability
/// (`Effect::rule_about`), for the player it's judged for, in words.
fn rule_words(
    state: &GameState,
    viewer: Option<PlayerId>,
    rule: &StaticAbility,
    you: PlayerId,
) -> String {
    use crate::ability::{Instead, ProposedEvent as Event};
    match rule {
        StaticAbility::Restriction { restriction, .. } => {
            restriction_words(state, viewer, restriction, Some(you))
        }
        StaticAbility::Replace {
            event: Event::PutIntoGraveyard { what },
            instead: Instead::Exile,
        } if what.zone == FilterZone::Battlefield => {
            tr!("view-temporary-exile-instead-of-dying")
        }
        StaticAbility::Replace {
            event: Event::PutIntoGraveyard { .. },
            instead: Instead::Exile,
        } => tr!("view-temporary-exile-instead-of-graveyard"),
        StaticAbility::Replace {
            event: Event::PutIntoGraveyard { .. },
            instead: Instead::PutOnBottomOfLibrary,
        } => tr!("view-temporary-library-bottom-instead-of-graveyard"),
        StaticAbility::Replace {
            event: Event::LeavesBattlefield { .. },
            instead: Instead::Exile,
        } => tr!("view-temporary-exile-instead-of-leaving"),
        StaticAbility::DamageCantBePrevented {
            from: None,
            or_redirected: true,
            ..
        } => tr!("view-temporary-damage-to-it-fixed"),
        StaticAbility::DamageCantBePrevented {
            or_redirected: true,
            ..
        } => tr!("view-temporary-damage-from-it-fixed"),
        StaticAbility::DamageCantBePrevented { .. } => {
            tr!("view-temporary-damage-cant-be-prevented")
        }
        StaticAbility::AdditionalLoyaltyActivation { .. } => {
            tr!("view-temporary-additional-loyalty-activation")
        }
        StaticAbility::LoyaltyActivationsEachTurn { times, .. } => {
            tr!("view-temporary-loyalty-activations", count = *times)
        }
        other => describe_ability(&Ability::Static(other.clone())),
    }
}

/// A prevention or redirection shield (rule 615.7) about `id`, in words.
fn shield_words(shield: &crate::state::PreventionShield, id: ObjectId) -> String {
    let dealt_by_it = shield.source == Some(id) && !shield.objects.contains(&id);
    let prevents = matches!(shield.action, crate::effect::ShieldAction::Prevent);
    match (dealt_by_it, shield.amount, shield.combat) {
        _ if !prevents || shield.next_only => tr!("view-temporary-prevention-shield"),
        (true, None, Some(true)) => tr!("view-temporary-prevent-combat-damage-dealt"),
        (true, None, None) => tr!("view-temporary-prevent-damage-dealt"),
        (false, None, Some(true)) => tr!("view-temporary-prevent-combat-damage-to"),
        (false, Some(n), None) => tr!("view-temporary-prevent-next-damage", count = n),
        _ => tr!("view-temporary-prevention-shield"),
    }
}

/// The until-end-of-turn effects (611.2) on `id`: P/T changes summed into
/// one, then one entry per other effect; words about players for
/// `viewer`.
fn temporary_effects(state: &GameState, id: ObjectId, viewer: Option<PlayerId>) -> Vec<String> {
    use crate::state::{ContinuousEffectKind as K, Duration};
    let mut power = 0;
    let mut toughness = 0;
    let mut out = vec![];
    for e in &state.continuous_effects {
        // A shield may say what it's about by its qualities (611.2c).
        let about_it = e.affected.contains(&id)
            || matches!(&e.kind, K::PreventionShield(sh) if sh.matching.iter().any(|f| {
                let by = Asker::new(sh.controller, sh.origin);
                crate::engine::targets::object_matches(state, f, id, by)
            }));
        if e.duration != Duration::UntilEndOfTurn || !about_it {
            continue;
        }
        let text = match &e.kind {
            K::ModifyPowerToughness {
                power: p,
                toughness: t,
            } => {
                power += p;
                toughness += t;
                continue;
            }
            K::GainAbility(a) => match a.as_ref() {
                Ability::Keyword(k) => keyword_name(k),
                other => describe_ability(other),
            },
            K::ControlChange { .. } => tr!("view-temporary-control-changed"),
            K::Characteristics(_) => tr!("view-temporary-characteristics"),
            K::SwitchPowerToughness => tr!("view-temporary-switched"),
            K::RegenerationShield | K::RegenerationShieldThen(_) => {
                tr!("view-temporary-regeneration-shield")
            }
            K::ChangeText { from, to } => tr!(
                "view-temporary-text-changed",
                from = from.to_string(),
                to = to.to_string()
            ),
            K::RulesText { .. } => tr!("view-temporary-rules-text"),
            K::PreventionShield(shield) => shield_words(shield, id),
            K::CopyEnds { .. } => tr!("view-temporary-copy"),
            K::ExileAsItResolves { .. } => tr!("view-temporary-exile-as-it-resolves"),
            K::PlayerAbilities { holder } => {
                let Some(o) = state.object(*holder) else {
                    continue;
                };
                for a in o.card.abilities.iter() {
                    let text = match a {
                        Ability::Static(st) => rule_words(state, viewer, st, o.controller),
                        other => describe_ability(other),
                    };
                    if !out.contains(&text) {
                        out.push(text);
                    }
                }
                continue;
            }
        };
        if !out.contains(&text) {
            out.push(text);
        }
    }
    if power != 0 || toughness != 0 {
        out.insert(
            0,
            tr!(
                "view-temporary-pt",
                power = signed(power),
                toughness = signed(toughness)
            ),
        );
    }
    out
}

/// A player's dungeon in the command zone and their venture marker (rules
/// 309.4, 309.4a), for display (`dungeon_view`). Its strings
/// are words to show.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct DungeonView {
    /// The dungeon card's object in the command zone.
    pub dungeon: ObjectId,
    pub oracle_id: Option<crate::card::OracleId>,
    /// Its name in words.
    pub name: String,
    /// The room the venture marker is in (an index into `rooms`).
    pub room: u32,
    pub rooms: Vec<RoomView>,
}

/// A room of a dungeon (rules 309.4, 309.4b-c).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct RoomView {
    /// Its name in words.
    pub name: String,
    /// Its room ability in words, as printed.
    pub text: String,
    /// The rooms its arrows lead to (indices into `DungeonView::rooms`);
    /// none for the bottommost room.
    pub next: Vec<u32>,
}

/// Rules 309.3 / 309.4: the dungeon `player` owns in the command zone, with
/// its rooms and where their venture marker is; `None` if they have none.
pub fn dungeon_view(state: &GameState, player: PlayerId) -> Option<DungeonView> {
    let id = crate::mechanics::dungeon::dungeon_of(state, player)?;
    let obj = state.object(id)?;
    let texts: Vec<String> = obj
        .card
        .abilities
        .iter()
        .filter_map(|a| match a {
            crate::ability::Ability::Triggered(t) => t.text.clone(),
            _ => None,
        })
        .collect();
    Some(DungeonView {
        dungeon: id,
        oracle_id: obj.card.oracle_id.clone(),
        name: crate::i18n::card_name(&obj.card.name),
        room: obj.venture_room.unwrap_or(0),
        rooms: obj
            .card
            .rooms
            .iter()
            .enumerate()
            .map(|(i, r)| RoomView {
                name: crate::i18n::card_text(&r.name),
                text: texts
                    .get(i)
                    .map(|t| crate::i18n::card_text(t))
                    .unwrap_or_default(),
                next: r.next.clone(),
            })
            .collect(),
    })
}
