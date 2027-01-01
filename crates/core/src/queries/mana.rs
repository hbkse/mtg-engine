//! Mana: the mana abilities a player could activate to pay a cost, and
//! the search for mana sources that pay for an action (auto-tapping),
//! which tries each candidate payment with `apply` itself.

use super::abilities::{ManaOptionsPaidWith, mana_options_paid_with};
use super::costs::{
    Attempt, CostChoice, CostChoiceKind, cost_choices, cost_choices_with_x, first_payment,
};
use super::describe::describe_mana_ability;
use crate::ability::{Ability, ActivatedAbility, Cost};
use crate::action::{AdditionalCost, ApplyFlags, GameAction, ManaSource, Payment};
use crate::card::CardType;
use crate::effect::{Amount, Condition, Effect, ManaProduce, Objects, Quantity};
use crate::engine::casting::{
    least_mana_to_activate, mana_still_needed, objects_paid, restricted_mana, with_unpaid,
};
use crate::engine::replacement::{ManaChange, changed_mana, mana_changes};
use crate::engine::triggers::{
    AddsToTapping, adds_to_tapping, most_added_to_tapping, most_mana_added,
};
use crate::error::InvalidAction;
use crate::i18n::tr;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::{Color, KeptMana, ManaSymbol, ManaType, ManaUnit, MaySpend, UnpaidMana};
use crate::state::GameState;
use crate::walk::{Visitor, Walk};
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// A mana ability the client can list in a `Payment`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct ManaSourceOption {
    pub object: ObjectId,
    pub ability: usize,
    pub name: String,
    pub description: String,
    /// For "add one mana of any color"-style abilities: the choices. For
    /// one adding fixed mana of several types (`produces`), the choices a
    /// triggered mana ability gives ("add one mana of any type that land
    /// produced", rule 106.12a), if one does.
    pub options: Vec<ManaType>,
    /// For fixed-mana abilities ("{T}: Add {B}"): the mana it adds.
    pub produces: Vec<ManaType>,
    /// "Add N mana in any combination of colors" (rule 106.1a): N, the
    /// number of colors (among `options`) to name in the payment's
    /// `AdditionalCost::ManaCombination`; 0 for other abilities.
    pub combination: u32,
    /// Rule 106.1a: "two mana of any one color and two mana of any other
    /// color", "two mana of different colors": how much of the `combination`
    /// is of each color, no color twice (`[2, 2]`, `[1, 1]`); empty when its
    /// colors are free.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub combination_counts: Vec<u32>,
    /// Rule 106.12a: with a `combination`: when the colors named for it are
    /// of several types, one of them is to be chosen too (`ManaSource::
    /// mana_choice`), the one a triggered mana ability adds ("one mana of any
    /// type that land produced").
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub asks_type: bool,
    /// The types the ability itself offers, apart from `options`
    /// ([`super::AbilityInfo::own_mana_options`]).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub own_options: Vec<ManaType>,
    /// Rules 106.3 / 107.4h: the source is a snow permanent, so its mana
    /// can pay {S}.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub snow: bool,
    /// "Choose a player. That player adds ..." (rules 605.3a, 106.4): the
    /// players it may add its mana for, named in the payment's
    /// `AdditionalCost::ManaAbilityPlayer` (none named: the activator);
    /// empty when it adds mana for its activator only.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub players: Vec<PlayerId>,
    /// Rule 605.3b: for a mana ability that chooses objects as it resolves
    /// ("reveal any number of creature cards ... from your hand. Add {G}
    /// for each card revealed this way"), the objects it may choose, named
    /// in the payment's `AdditionalCost::ManaAbilityChoice` (none named:
    /// none chosen); empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub choices: Vec<ObjectId>,
    /// How many of `choices` it chooses at most (0 when it chooses none).
    #[serde(default, skip_serializing_if = "is_zero")]
    pub choice_count: u32,
    /// Rules 605.1b / 605.4a: the permanents whose triggered mana ability
    /// "may add" mana as this taps its source for mana: each does unless
    /// the payment names it in `AdditionalCost::DeclineTriggeredMana`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub optional_mana_from: Vec<ObjectId>,
    /// Rules 602.2b / 605.3a: what its own costs need named ("sacrifice a
    /// creature"), in the payment's `ManaSource::costs`, each with its
    /// candidates as things stand (as [`super::AbilityInfo::costs`]). Not
    /// among them in the end: an object another source listed before it, or
    /// the card being cast, which is on the stack by then (601.2a).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub costs: Vec<CostChoice>,
    /// Rule 106.7: the types of `options` each object that may pay `costs`
    /// gives, for "any type the sacrificed land could produce"
    /// ([`super::AbilityInfo::mana_options_paid_with`]); empty otherwise.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub options_paid_with: Vec<ManaOptionsPaidWith>,
}

impl ManaSourceOption {
    /// Rule 106.1a: every combination of colors its `combination_counts`
    /// allow; none when its colors are free.
    pub fn different_colors(&self) -> Vec<Vec<ManaType>> {
        match self.combination_counts.is_empty() {
            true => vec![],
            false => crate::effect::different_colors(&self.options, &self.combination_counts),
        }
    }

    /// Whether activating it needs something named for its own costs
    /// (`ManaSource::costs`): one that isn't optional, nor "or pay [mana]".
    pub fn names_objects(&self) -> bool {
        self.costs.iter().any(|c| {
            !c.optional
                && c.mana.is_none()
                && (c.count > 0 || c.power.is_some_and(|p| p > 0) || c.mana_value.is_some())
        })
    }
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// Rule 106.1a: how many mana an "any combination of colors" ability adds
/// (0 for any other effect); rule 107.3a: with `x`, the X announced for
/// its cost ("add X mana in any combination of colors"), else the X of its
/// source.
pub(crate) fn combination_count(
    state: &GameState,
    by: PlayerId,
    source: ObjectId,
    ability: &ActivatedAbility,
    x: Option<u32>,
) -> u32 {
    match ability.effect.mana_produced() {
        // Rule 106.5: with no color to choose ("of its colors", all
        // colorless), no mana.
        Some(ManaProduce::AnyCombination { .. })
            if combination_options(state, by, source, &ability.effect).is_empty() =>
        {
            0
        }
        // Rule 106.12b: "it produces mana of a color of your choice
        // instead": that one choice is made (`GameState::mana_choices`).
        Some(ManaProduce::AnyCombination { .. } | ManaProduce::DifferentColors { .. })
            if !state.replaced_mana_choices(by, source, ability).is_empty() =>
        {
            0
        }
        Some(ManaProduce::AnyCombination { count, .. }) => match x {
            Some(x) => {
                let mut ctx = crate::state::ResolutionContext::new(by, source);
                ctx.x = x;
                crate::engine::resolve::amount(state, &ctx, count).max(0) as u32
            }
            None => state.evaluate_amount(count, by, Some(source)).max(0) as u32,
        },
        Some(ManaProduce::DifferentColors { counts, .. }) => counts.iter().sum(),
        _ => 0,
    }
}

/// Rule 106.1a: how much of a combination is of each color, no color twice
/// (`ManaSourceOption::combination_counts`).
pub(crate) fn combination_counts(effect: &Effect) -> Vec<u32> {
    match effect.mana_produced() {
        Some(ManaProduce::DifferentColors { counts, .. }) => counts.clone(),
        _ => vec![],
    }
}

/// Rule 106.1a: the types each mana of an "any combination" ability may
/// be (the five colors, or the types it names).
pub(crate) fn combination_options(
    state: &GameState,
    by: PlayerId,
    source: ObjectId,
    effect: &Effect,
) -> Vec<ManaType> {
    match effect.mana_produced() {
        Some(ManaProduce::AnyCombination {
            options, colors_of, ..
        }) => state.combination_types(
            options,
            colors_of.as_ref(),
            crate::engine::asker::Asker::new(by, Some(source)),
        ),
        Some(ManaProduce::DifferentColors { options, .. }) => options.clone(),
        _ => vec![],
    }
}

/// The mana abilities `player` could activate to pay a cost: those of
/// their permanents and those of others' that any player may activate (a
/// tapped one's only when its cost doesn't tap it, rule
/// 605.1a: "Sacrifice a Goblin: Add {R}" works while it's tapped), then
/// those of cards in their hand that function only there (rules 605.1a,
/// 113.6j: "exile this card from your hand: add {R}").
///
/// While an effect has them play a card with mana only from certain sources,
/// only those.
pub fn mana_sources(state: &GameState, player: PlayerId) -> Vec<ManaSourceOption> {
    let _layers = state.layer_session();
    let only_from = crate::engine::casting::forced_play_mana(state, player);
    let mut out = vec![];
    let permanents = state.permanents().map(|o| (o, false));
    let in_hand = state
        .player(player)
        .hand
        .iter()
        .filter_map(|id| state.object(*id))
        .map(|o| (o, true));
    for (obj, from_hand) in permanents.chain(in_hand) {
        if only_from.is_some_and(|f| {
            !crate::engine::targets::object_matches(
                state,
                f,
                obj.id,
                crate::engine::asker::Asker::new(player, None),
            )
        }) {
            continue;
        }
        for (i, a) in state.ability_list(obj.id).iter().enumerate() {
            let Ability::Activated(a) = a else { continue };
            // Rule 602.5e: "activate only as an instant": not to pay a cost.
            if !a.mana_ability || a.only_as_instant || a.functions_only_from_hand() != from_hand {
                continue;
            }
            // Rules 602.2 / 602.1b: its controller, or whoever it says
            // ("any player may activate this ability").
            if !from_hand && !crate::engine::casting::is_activator(state, obj, a, player) {
                continue;
            }
            // Rule 602.2b: a tapped permanent can't pay {T} again.
            if obj.tapped && a.costs.iter().any(|c| matches!(c, Cost::Tap)) {
                continue;
            }
            // Rule 302.6: nor can a creature its controller hasn't controlled
            // since the turn began pay {T} or {Q}.
            if a.costs.iter().any(|c| matches!(c, Cost::Tap | Cost::Untap))
                && !crate::engine::casting::can_activate_tap_abilities(state, obj.id)
            {
                continue;
            }
            let combination = combination_count(state, player, obj.id, a, None);
            // Every kind of mana listed (no `_` arm), so a new one fails to
            // compile here until someone decides whether the client chooses.
            let (options, produces) = match a.effect.mana_produced() {
                // Rule 106.12b: a type a replacement effect has them choose.
                // Also of an ability whose mana depends on a condition.
                _ if !state.replaced_mana_choices(player, obj.id, a).is_empty() => {
                    (state.mana_choices_of_ability(player, obj.id, a), vec![])
                }
                // Rule 106.1a: the colors of each mana, named in the payment's
                // `AdditionalCost::ManaCombination`.
                Some(ManaProduce::AnyCombination { .. } | ManaProduce::DifferentColors { .. }) => (
                    combination_options(state, player, obj.id, &a.effect),
                    vec![],
                ),
                // "Add {B} or {R}", "any color", "any one color, N of it",
                // "any color that ... could produce" (rule 106.7): the
                // engine lists the choices (`ManaSource::mana_choice`).
                Some(
                    ManaProduce::Choice { .. }
                    | ManaProduce::ChoiceCounted { .. }
                    | ManaProduce::ChoiceOrChosenColor { .. }
                    | ManaProduce::CircledColors
                    | ManaProduce::CouldProduce { .. },
                ) => (state.mana_choices_of_ability(player, obj.id, a), vec![]),
                // As replaced (rule 106.12b), when that can come out only
                // one way.
                Some(ManaProduce::Fixed(mana)) => {
                    let mut replaced = crate::engine::replacement::possible_replaced_mana(
                        state,
                        obj.id,
                        player,
                        a.costs.contains(&Cost::Tap),
                        mana.clone(),
                    );
                    match (replaced.pop_first(), replaced.is_empty()) {
                        (Some(only), true) => (vec![], only),
                        _ => (vec![], mana.clone()),
                    }
                }
                // No choice as it's activated: the engine works out the mana
                // (a hybrid symbol's half, 106.8, is asked as it resolves).
                Some(
                    ManaProduce::ChosenColor { .. }
                    | ManaProduce::NotedType
                    | ManaProduce::NotedTypeAndAmount
                    | ManaProduce::Per { .. }
                    | ManaProduce::OneOfTypesProduced
                    | ManaProduce::AnyOfTypesProduced { .. }
                    | ManaProduce::ManaCostOf(_)
                    | ManaProduce::ColoredSymbolsOf(_)
                    | ManaProduce::EachColorAmong(_)
                    | ManaProduce::CommanderColorIdentity
                    | ManaProduce::Symbols(_),
                )
                | None => (vec![], vec![]),
            };
            // Rule 106.12a: the type a triggered mana ability adds ("one mana
            // of any type that land produced"), when it has no other choice.
            let options = if options.is_empty() && combination == 0 {
                crate::engine::casting::triggered_type_choices(state, obj.id, a, player, &[])
            } else {
                options
            };
            let asks_type = combination > 0 && asks_type(state, obj.id, a, player, &options);
            // Rule 605.3b: a choice it makes as it resolves.
            let (choices, choice_count) = match crate::engine::casting::mana_ability_choose(a) {
                Some(Effect::ChooseObjects { filter, count, .. }) => (
                    state.objects_matching(filter, player, Some(obj.id)),
                    state.evaluate_amount(count, player, Some(obj.id)).max(0) as u32,
                ),
                _ => (vec![], 0),
            };
            out.push(ManaSourceOption {
                object: obj.id,
                ability: i,
                name: obj.card.name.clone(),
                description: describe_mana_ability(a),
                options,
                produces,
                combination,
                combination_counts: match combination {
                    0 => vec![],
                    _ => combination_counts(&a.effect),
                },
                asks_type,
                own_options: state.own_mana_choices(player, obj.id, a),
                snow: state
                    .characteristics_arc(obj.id)
                    .is_some_and(|c| c.supertypes.contains(&crate::card::Supertype::Snow)),
                players: if crate::engine::casting::chooses_mana_player(a) {
                    state.players_in_game().collect()
                } else {
                    vec![]
                },
                choices,
                choice_count,
                optional_mana_from: crate::engine::casting::optional_triggered_mana(
                    state, obj.id, a,
                ),
                costs: {
                    let mut costs = a.costs.clone();
                    costs.extend(crate::engine::casting::costs_added_to_activation(
                        state, a, player, obj.id,
                    ));
                    cost_choices(state, player, obj.id, &costs)
                },
                options_paid_with: mana_options_paid_with(state, player, obj.id, a),
            });
        }
    }
    out
}

/// Rule 106.12a: whether a triggered mana ability of "any type that land
/// produced" asks `player` for one as `ability` adds a combination of
/// several of `colors`.
pub(crate) fn asks_type(
    state: &GameState,
    source: ObjectId,
    ability: &ActivatedAbility,
    player: PlayerId,
    colors: &[ManaType],
) -> bool {
    !crate::engine::casting::triggered_type_choices(state, source, ability, player, colors)
        .is_empty()
}

/// The color or type of one mana that a triggered mana ability adds as a
/// permanent is tapped for mana ([`triggered_mana_asked`]).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, JsonSchema)]
pub struct TriggeredManaAsk {
    /// The permanent whose ability it is (one listed in
    /// `optional_mana_from` adds nothing once declined, but keeps its place).
    pub by: ObjectId,
    pub options: Vec<ManaType>,
}

/// Rules 106.1a / 605.3b / 605.4a: what the triggered mana abilities ("its
/// controller adds an additional one mana of any color") ask for as `player`
/// activates mana ability `ability` of `source`, with the type
/// (`mana_choice`) and colors (`combination`) chosen for its own mana: one
/// for each mana, in the order `AdditionalCost::TriggeredManaChoice` names
/// them. Any not named there is `mana_choice` where that's an option, else
/// the engine takes one: a client names them all.
pub fn triggered_mana_asked(
    state: &GameState,
    player: PlayerId,
    source: ObjectId,
    ability: usize,
    mana_choice: Option<ManaType>,
    combination: &[ManaType],
) -> Vec<TriggeredManaAsk> {
    let _layers = state.layer_session();
    let abilities = state.ability_list(source);
    let Some(Ability::Activated(a)) = abilities.get(ability) else {
        return vec![];
    };
    crate::engine::casting::triggered_mana_asked(state, source, a, player, mana_choice, combination)
        .into_iter()
        .map(|(by, options)| TriggeredManaAsk { by, options })
        .collect()
}

/// A way to choose the mana of a mana ability, and of the triggered ones
/// it sets off.
#[derive(Clone, Debug, PartialEq)]
pub struct ManaWay {
    /// `ManaSource::mana_choice`.
    pub mana_choice: Option<ManaType>,
    /// What it names in the payment's `additional`.
    pub named: Vec<AdditionalCost>,
}

/// `way`, once for each choice of colors for the triggered mana abilities
/// that ask for them as `source` is activated that way; just `way` when
/// none does.
pub fn with_triggered_mana(
    state: &GameState,
    player: PlayerId,
    source: &ManaSourceOption,
    combination: &[ManaType],
    way: ManaWay,
) -> Vec<ManaWay> {
    let (object, ability) = (source.object, source.ability);
    let choice = way.mana_choice;
    let asked = triggered_mana_asked(state, player, object, ability, choice, combination);
    if asked.iter().all(|a| a.options.len() < 2) {
        return vec![way];
    }
    let mut all: Vec<Vec<ManaType>> = vec![vec![]];
    for ask in &asked {
        all = all
            .into_iter()
            .flat_map(|named| {
                ask.options.iter().map(move |m| {
                    let mut named = named.clone();
                    named.push(*m);
                    named
                })
            })
            .collect();
    }
    all.into_iter()
        .map(|mana| {
            let mut way = way.clone();
            way.named.push(AdditionalCost::TriggeredManaChoice {
                source: object,
                mana,
            });
            way
        })
        .collect()
}

/// What paying with `m` tries: each type it offers; for a combination of
/// colors (rule 106.1a), each combination; for the counters it removes any
/// number of (107.3a), each number, the fewest first; and with each, the
/// triggered mana abilities' colors. `x` is the X announced for another cost
/// of its own, or 0.
fn ways_of(state: &GameState, player: PlayerId, m: &ManaSourceOption, x: u32) -> Vec<ManaWay> {
    let abilities = state.ability_list(m.object);
    let Some(Ability::Activated(a)) = abilities.get(m.ability) else {
        return vec![];
    };
    let produced = only_mana_produced(&a.effect);
    let counters = a.costs.iter().find_map(|c| match c {
        Cost::RemoveXCounters(counter) => Some(state.object(m.object)?.counter(counter)),
        _ => None,
    });
    // With each X, how many mana of a combination.
    let with_x = |x| {
        let made = produced.and_then(|mana| made_with_x(mana, x));
        let combined = matches!(produced, Some(ManaProduce::AnyCombination { .. }));
        (made != Some(0)).then(|| (x, made.filter(|_| combined).unwrap_or(0)))
    };
    let ways: Vec<(u32, u32)> = match counters {
        _ if x > 0 => with_x(x).into_iter().collect(),
        None => vec![(0, m.combination)],
        Some(most) => (0..=most).filter_map(with_x).collect(),
    };
    let mut out = vec![];
    for (x, combination) in ways {
        let announced = (x > 0).then_some(AdditionalCost::ManaAbilityX {
            source: m.object,
            ability: m.ability,
            x,
        });
        let chosen: Vec<(Option<ManaType>, Vec<ManaType>)> = match combination {
            0 if m.options.is_empty() => vec![(None, vec![])],
            0 => m.options.iter().map(|o| (Some(*o), vec![])).collect(),
            n => {
                let all = match m.combination_counts.is_empty() {
                    true => free_combinations(&m.options, n as usize),
                    false => m.different_colors(),
                };
                all.into_iter()
                    .map(|mana| (mana.first().copied(), mana))
                    .collect()
            }
        };
        for (mana_choice, mana) in chosen {
            let combined = (!mana.is_empty()).then(|| AdditionalCost::ManaCombination {
                source: m.object,
                ability: m.ability,
                mana: mana.clone(),
            });
            let named = announced.iter().cloned().chain(combined).collect();
            let way = ManaWay { mana_choice, named };
            out.extend(with_triggered_mana(state, player, m, &mana, way));
        }
    }
    out
}

/// How many mixed combinations of colors paying tries for one source.
const MAX_COMBINATIONS: usize = 300;

/// Rule 106.1a: `n` mana in any combination of `options`: all of one type,
/// then the mixed ones, if they aren't too many.
fn free_combinations(options: &[ManaType], n: usize) -> Vec<Vec<ManaType>> {
    let mut out: Vec<Vec<ManaType>> = options.iter().map(|o| vec![*o; n]).collect();
    if n < 2 {
        return out;
    }
    // Where each type's share ends, among `n` mana and the ends.
    let ends = options.len().saturating_sub(1);
    let mixed: Vec<Vec<ManaType>> = super::each_combination(n + ends, ends)
        .map(|ends| {
            let mut mana = vec![];
            for (i, o) in options.iter().enumerate() {
                let to = ends.get(i).map_or(n, |end| end - i);
                mana.resize(to, *o);
            }
            mana
        })
        .filter(|mana| mana.iter().any(|m| *m != mana[0]))
        .take(MAX_COMBINATIONS + 1)
        .collect();
    if mixed.len() <= MAX_COMBINATIONS {
        out.extend(mixed);
    }
    out
}

/// Rule 107.3a: how much mana `mana` is with this X announced for its cost,
/// if that's what says how much.
fn made_with_x(mana: &ManaProduce, x: u32) -> Option<u32> {
    let (ManaProduce::ChoiceCounted { count, .. }
    | ManaProduce::AnyCombination { count, .. }
    | ManaProduce::ChosenColor { count }) = mana
    else {
        return None;
    };
    match count {
        Amount::X => Some(x),
        Amount::Plus(more, n) if **more == Amount::X => Some(x.saturating_add_signed(*n)),
        _ => None,
    }
}

/// How many candidate payments `auto_payment` tries before giving up.
pub(crate) const AUTO_PAY_BUDGET: usize = 20_000;

/// Finds mana sources that pay for `action` (a `CastSpell`,
/// `ActivateAbility`, `Plot`, `Foretell`, `Suspend`, `TurnFaceUp` (rule 708.7),
/// `TakeSpecialAction`, `Unlock`, `PayCost`, or a `DeclareAttackers` /
/// `DeclareBlockers` with a cost to attack or block, rules 508.1h /
/// 509.1d), the way a client would auto-tap: mana
/// already floating first, then the fewest sources, lands before other
/// permanents; of as many, those that leave the player's other cards and
/// abilities the mana they need, an artifact before a land for that but
/// nothing that gives up more. Returns the action with its payment's `mana_sources` filled
/// in (anything else in the payment is kept), or `Err` with the engine's
/// reason when no choice of sources works. Each candidate is tried with
/// `apply`, so what it returns is accepted.
///
/// It pays with mana only: the permanents or cards a cost-paying keyword
/// pays with (convoke, improvise, delve) are the player's choice, named in
/// the action (`cast_info`'s `costs`) and kept; `cast_action` also tries
/// them (`find_payment_with_keyword_payers`).
///
/// A mana ability whose own cost names objects ("Tap an untapped Elf you
/// control: Add {G}") is used only when nothing else pays, and one that
/// gives them up ("Sacrifice a creature: ...", a discard, an exile) never:
/// the player names it (`ManaSource::costs`).
pub fn auto_payment(state: &GameState, action: &GameAction) -> Result<GameAction, String> {
    find_payment(state, action, AUTO_PAY_BUDGET)
}

/// The payment an action carries, if it has one.
pub(super) fn payment_mut(a: &mut GameAction) -> Option<&mut Payment> {
    match a {
        GameAction::CastSpell { payment, .. }
        | GameAction::ActivateAbility { payment, .. }
        | GameAction::Plot { payment, .. }
        | GameAction::Foretell { payment, .. }
        | GameAction::Suspend { payment, .. }
        | GameAction::TurnFaceUp { payment, .. }
        | GameAction::TakeSpecialAction { payment, .. }
        | GameAction::PutCompanionIntoHand { payment, .. }
        | GameAction::Unlock { payment, .. }
        | GameAction::DeclareAttackers { payment, .. }
        | GameAction::DeclareBlockers { payment, .. } => Some(payment),
        GameAction::PayCost {
            payment: Some(payment),
            ..
        } => Some(payment),
        // No payment. Listed one by one (no `_` arm) so an action gaining a
        // payment fails to compile here until it's auto-paid too.
        GameAction::PayCost { payment: None, .. }
        | GameAction::PassPriority { .. }
        | GameAction::PlayLand { .. }
        | GameAction::AssignCombatDamage { .. }
        | GameAction::ChooseObjects { .. }
        | GameAction::ChooseTargets { .. }
        | GameAction::ChooseOption { .. }
        | GameAction::ChooseName { .. }
        | GameAction::KeepHand { .. }
        | GameAction::Mulligan { .. }
        | GameAction::Concede { .. } => None,
        // Rule 616.1e: the client pays the action it wraps, then wraps it.
        GameAction::WithReplacementOrder { .. } => None,
    }
}

/// Rules 107.4f / 118.13: the symbols of the mana cost `action` pays (its
/// other choices made) that may each be paid with 2 life, by
/// `Payment::phyrexian_life`: Phyrexian ones, and those an effect lets its
/// player pay life for. Found by `apply`'s own refusal to pay life for too
/// many, so they're those of the total cost as it's determined (601.2f).
pub fn life_payable_symbols(state: &GameState, action: &GameAction) -> Vec<ManaSymbol> {
    symbols_payable_with_life(state, action).unwrap_or_default()
}

/// [`life_payable_symbols`]; `None` when `action` is refused before its
/// cost is reached (a choice the cost depends on is still to be made).
fn symbols_payable_with_life(state: &GameState, action: &GameAction) -> Option<Vec<ManaSymbol>> {
    let mut probe = action.clone();
    let payment = payment_mut(&mut probe)?;
    payment.mana_sources.clear();
    payment.life_for.clear();
    payment.phyrexian_life = u32::MAX;
    match crate::apply(state, probe, &ApplyFlags::NONE) {
        Err(InvalidAction::NotPayableWithLife { payable, .. }) => Some(payable),
        _ => None,
    }
}

pub use crate::engine::casting::{CastingCost, ManaNeeded};

/// What trying an action told of the mana it takes ([`mana_taken`]).
#[derive(Clone, Debug, Default)]
pub struct ManaTaken {
    /// What the costs the pool paid take; `None` if several players paid.
    pub paid: Option<ManaNeeded>,
    /// The cost the pool couldn't pay, if that's how it failed.
    pub short_of: Option<UnpaidMana>,
    /// The total cost of the spell it casts, if it got that far: before the
    /// spell's targets are checked, so also when those are still missing.
    pub casting: Option<CastingCost>,
    /// The symbols of its cost that may be paid with life, if it got that
    /// far: [`life_payable_symbols`].
    pub life_payable: Option<Vec<ManaSymbol>>,
}

/// `try_it`, which applies one action, and what that told of the mana the
/// action takes: enough to tell that no mana the player has would pay for it
/// without trying each way to.
pub fn mana_taken<R>(try_it: impl FnOnce() -> R) -> (R, ManaTaken) {
    use crate::engine::casting::{casting_cost, with_from_pool, with_life_payable};
    let (((tried, pool), short_of), casting) =
        casting_cost(|| with_unpaid(vec![], || with_from_pool(|| with_life_payable(try_it))));
    let (tried, life_payable) = tried;
    let taken = ManaTaken {
        paid: pool.paid(),
        short_of,
        casting,
        life_payable,
    };
    (tried, taken)
}

/// The total cost of the spell `action` casts (its payment as it is, its
/// targets perhaps still missing): what tells which mana could pay it
/// ([`UnpaidMana::could_be_paid_with`]). `None` if it's refused before that's
/// determined, or another player may pay part of it (assist).
pub fn total_cost(state: &GameState, action: &GameAction) -> Option<UnpaidMana> {
    crate::engine::casting::total_cost_of(|| {
        crate::apply(state, action.clone(), &ApplyFlags::NONE).is_ok()
    })
}

/// How much of a cost may be paid with life (`life_payable`).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
pub struct LifePayable {
    /// How many of its symbols may each be paid with 2 life: the most
    /// `Payment::phyrexian_life` can be.
    pub count: u32,
    /// The words that offer it; none when there are none.
    #[serde(default)]
    pub label: Option<String>,
}

/// Rules 107.4f / 118.13: how many symbols of the cost `action` pays may be
/// paid with life, for the ways and additional costs it names so far; its
/// targets may still be missing. `None` when that can't be told yet.
pub fn life_payable(state: &GameState, action: &GameAction) -> Option<LifePayable> {
    let symbols = symbols_payable_with_life(state, action)?;
    Some(LifePayable {
        count: symbols.len() as u32,
        label: life_label(&symbols),
    })
}

/// The words offering to pay 2 life for each of `symbols`.
pub(super) fn life_label(symbols: &[ManaSymbol]) -> Option<String> {
    match symbols {
        [] => None,
        [symbol] => Some(tr!("cast-phyrexian-one", symbol = symbol.to_string())),
        all if all.iter().all(|s| s.is_phyrexian()) => Some(tr!("cast-phyrexian-several")),
        _ => Some(tr!("cast-life-for-mana-several")),
    }
}

/// `action` paying these symbols of its cost with life (`payable`: all that
/// may be), naming them only when others could be paid instead.
pub fn paying_life_for(
    action: &GameAction,
    symbols: &[ManaSymbol],
    payable: &[ManaSymbol],
) -> GameAction {
    let mut action = action.clone();
    if let Some(p) = payment_mut(&mut action) {
        p.phyrexian_life = symbols.len() as u32;
        p.life_for = if payable.starts_with(symbols) {
            vec![]
        } else {
            symbols.to_vec()
        };
    }
    action
}

/// The search behind [`auto_payment`]: `action` with mana sources that
/// make it legal, trying at most `budget` candidates for each choice of
/// symbols paid with life. Rules 107.4f / 119.4: mana pays them when it can;
/// otherwise 2 life each, one more symbol at a time (from the number the
/// action already pays with life).
pub(crate) fn find_payment(
    state: &GameState,
    action: &GameAction,
    budget: usize,
) -> Result<GameAction, String> {
    search_payment(state, action, budget, false)
}

/// [`find_payment`], also paying with what lets permanents or cards pay
/// part of a cost in place of mana (rules 702.51a convoke: untapped
/// creatures; 702.126a improvise: untapped artifacts; 702.66a delve: cards
/// exiled from the graveyard; 602.1e: creatures tapped rather than paying
/// an activation cost's mana) when the action names none of that kind, and,
/// when nothing else pays, with mana abilities that give objects up
/// ("Sacrifice a creature: Add ..."): whether it can be done at all
/// (`can_cast`, `can_activate`).
pub(crate) fn find_payment_with_keyword_payers(
    state: &GameState,
    action: &GameAction,
    budget: usize,
) -> Result<GameAction, String> {
    search_payment(state, action, budget, true)
}

fn search_payment(
    state: &GameState,
    action: &GameAction,
    budget: usize,
    keywords: bool,
) -> Result<GameAction, String> {
    // Rule 601.3: cast by the permission it names, on its terms.
    let named;
    let state = match action {
        GameAction::CastSpell {
            player,
            card: crate::action::CardToPlay::Object(card),
            permission: Some(source),
            ..
        } => {
            named = super::played_by(state, *player, *card, *source);
            &named
        }
        _ => state,
    };
    let first = match search_life_payment(state, action, budget, keywords, &[]) {
        Ok(paid) => return Ok(paid),
        Err(NoPayment::Settled(e)) => return Err(e),
        Err(NoPayment::NoneFound(e) | NoPayment::NoneAsCounted(e)) => e,
    };
    // Nothing else pays.
    let naming = sources_naming_objects(state, action, keywords);
    if naming.is_empty() {
        return Err(first);
    }
    search_life_payment(state, action, budget, keywords, &naming).map_err(|_| first)
}

/// Why no payment was found, in words.
enum NoPayment {
    /// The action fails whatever pays for it.
    Settled(String),
    /// None of the ways tried pays.
    NoneFound(String),
    /// None pays, if what counts something for how much mana it makes would
    /// make as much as it counts now, which other sources could change.
    NoneAsCounted(String),
}

/// A mana ability with what its own costs name.
struct NamingSource {
    option: ManaSourceOption,
    /// The objects (`ManaSource::costs`).
    costs: Vec<AdditionalCost>,
    /// Rule 107.3a: the X announced for them (`AdditionalCost::ManaAbilityX`).
    x: u32,
}

/// How many ways of paying for one mana ability that names objects are
/// tried.
const MAX_NAMING: usize = 10;

/// Rules 602.2b / 605.3a: the mana abilities whose costs name objects, each
/// once for every set of objects that could pay for it, none in two sets
/// nor used by the action itself (its targets last); and those whose cost
/// has an X that says how much mana they make (107.3a), with each X. With
/// `giving_up`, also those whose cost gives the objects up rather than taps,
/// untaps or reveals them.
fn sources_naming_objects(
    state: &GameState,
    action: &GameAction,
    giving_up: bool,
) -> Vec<NamingSource> {
    let player = action.player();
    let mut taken: Vec<ObjectId> = payment_mut(&mut action.clone()).map_or(vec![], |p| {
        p.additional.iter().flat_map(objects_paid).collect()
    });
    let targets = match action {
        GameAction::CastSpell { card, targets, .. } => {
            if let crate::action::CardToPlay::Object(card) = card {
                taken.push(*card);
            }
            targets.as_slice()
        }
        GameAction::ActivateAbility {
            source, targets, ..
        } => {
            taken.push(*source);
            targets.as_slice()
        }
        _ => &[],
    };
    let mut out = vec![];
    for option in mana_sources(state, player) {
        let gives_up = |c: &CostChoice| {
            !matches!(
                c.kind,
                CostChoiceKind::Tap
                    | CostChoiceKind::TapX
                    | CostChoiceKind::Untap
                    | CostChoiceKind::Reveal
            )
        };
        let abilities = state.ability_list(option.object);
        let Some(Ability::Activated(ability)) = abilities.get(option.ability) else {
            continue;
        };
        let counts_x = own_x_says_how_much(ability);
        if !(option.names_objects() || counts_x)
            || taken.contains(&option.object)
            || (!giving_up && option.costs.iter().any(gives_up))
        {
            continue;
        }
        let mut taken = taken.clone();
        if ability.costs.contains(&Cost::Tap) {
            taken.push(option.object);
        }
        // With an X, the same objects may pay for each X.
        let mut costs = ability.costs.clone();
        if counts_x {
            costs.extend(crate::engine::casting::costs_added_to_activation(
                state,
                ability,
                player,
                option.object,
            ));
        }
        for i in 0..MAX_NAMING {
            let x = if counts_x { i as u32 + 1 } else { 0 };
            let mut choices = match counts_x {
                true => cost_choices_with_x(state, player, option.object, &costs, Some(x)),
                false => option.costs.clone(),
            };
            for c in &mut choices {
                c.keep(|id| !taken.contains(&id));
                // (Those with a value each are all used.)
                if c.values.is_empty() {
                    c.candidates
                        .sort_by_key(|id| targets.contains(&crate::target::Target::Object(*id)));
                }
            }
            let Some(costs) = first_payment(state, player, choices, x, &Attempt::first()) else {
                break;
            };
            let paid: Vec<ObjectId> = costs.iter().flat_map(objects_paid).collect();
            let mut option = option.clone();
            if !option.options_paid_with.is_empty() {
                option.options = state.mana_choices_for(player, option.object, ability, &paid);
            }
            out.push(NamingSource { option, costs, x });
            if counts_x {
                continue;
            }
            if paid.is_empty() {
                break;
            }
            taken.extend(paid);
        }
    }
    out
}

/// Rule 107.3a: whether an X announced for `ability`'s own cost, other than
/// a number of counters, says how much mana it makes ("{T}, Sacrifice X
/// Goats: Add X mana of any one color").
fn own_x_says_how_much(ability: &ActivatedAbility) -> bool {
    let announced = |c: &Cost| c.has_x() && !matches!(c, Cost::RemoveXCounters(_));
    ability.costs.iter().any(announced)
        && only_mana_produced(&ability.effect).is_some_and(|mana| made_with_x(mana, 1).is_some())
}

/// [`search_payment`] with the mana abilities that name nothing and those of
/// `naming`.
fn search_life_payment(
    state: &GameState,
    action: &GameAction,
    budget: usize,
    keywords: bool,
    naming: &[NamingSource],
) -> Result<GameAction, NoPayment> {
    let first = match find_mana_payment(state, action, budget, keywords, naming) {
        Ok(paid) => return Ok(paid),
        Err(e) => e,
    };
    let mut settled = matches!(first, NoPayment::Settled(_));
    let given = payment_mut(&mut action.clone()).map_or(0, |p| p.phyrexian_life) as usize;
    let payable = life_payable_symbols(state, action);
    for symbols in crate::mana::life_choices(&payable) {
        if symbols.len() <= given {
            continue;
        }
        let with_life = paying_life_for(action, &symbols, &payable);
        match find_mana_payment(state, &with_life, budget, keywords, naming) {
            Ok(paid) => return Ok(paid),
            Err(e) => settled &= matches!(e, NoPayment::Settled(_)),
        }
    }
    Err(match first {
        NoPayment::Settled(e) if !settled => NoPayment::NoneFound(e),
        first => first,
    })
}

/// A way of paying part of a cost with an object rather than mana (rules
/// 601.2h, 602.2b): tapping an untapped creature for convoke (702.51a) or
/// an untapped artifact for improvise (702.126a), exiling a card from the
/// graveyard for delve (702.66a), or tapping an untapped creature rather
/// than paying an activation cost's mana (602.1e).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum KeywordPayer {
    Convoke(ObjectId),
    Improvise(ObjectId),
    Delve(ObjectId),
    TapForMana(ObjectId),
}

impl KeywordPayer {
    fn object(self) -> ObjectId {
        match self {
            KeywordPayer::Convoke(o)
            | KeywordPayer::Improvise(o)
            | KeywordPayer::Delve(o)
            | KeywordPayer::TapForMana(o) => o,
        }
    }

    fn same_kind(self, other: KeywordPayer) -> bool {
        std::mem::discriminant(&self) == std::mem::discriminant(&other)
    }
}

/// The objects these costs tap, and those they take from where they are
/// (sacrificed, exiled, discarded, returned): neither pays twice (rule 118.3).
/// What's only revealed, chosen or untapped is in neither.
fn tapped_and_taken(costs: &[AdditionalCost]) -> (Vec<ObjectId>, Vec<ObjectId>) {
    use AdditionalCost as A;
    let (mut tapped, mut taken) = (vec![], vec![]);
    for cost in costs {
        match cost {
            A::Tap(_)
            | A::Convoke(_)
            | A::Improvise(_)
            | A::Waterbend(_)
            | A::Teamwork(_)
            | A::Conspire(_)
            | A::Harmonize(_) => tapped.extend(objects_paid(cost)),
            A::Untap(_)
            | A::Reveal(_)
            | A::Behold(_)
            | A::Choose(_)
            | A::Blight(_)
            | A::Unattach(_) => {}
            _ => taken.extend(objects_paid(cost)),
        }
    }
    (tapped, taken)
}

/// Whether a permanent's mana ability `mana` leaves it what `ability`, another
/// one it has, needs. Mana is made before the other costs are paid (rules
/// 601.2g-h, 602.2b): tapped for it, the permanent can still be sacrificed for
/// the ability, but nothing pays twice (118.3). Sacrificed for it, it isn't
/// there when the ability resolves.
fn pays_for_its_own(mana: &ActivatedAbility, ability: &ActivatedAbility) -> bool {
    let leaves = mana.costs.iter().any(Cost::takes_its_source);
    let taps = mana.costs.contains(&Cost::Tap);
    let twice = |cost: &Cost| match cost {
        Cost::Tap => taps || leaves,
        cost => leaves && cost.is_paid_by_its_source(),
    };
    let works = || match ability.modes.as_slice() {
        [] => works_without_its_source(&ability.effect),
        modes => (modes.iter()).any(|mode| works_without_its_source(&mode.effect)),
    };
    !ability.costs.iter().any(twice) && (!leaves || works())
}

/// Whether any part of an ability's effect is about more than the permanent it's
/// an ability of, so does something with that gone (rule 113.7a). What's only
/// asked of it, its power or that it deals the damage, goes by its last known
/// information (608.2h).
fn works_without_its_source(effect: &Effect) -> bool {
    /// How many parts there are, and whether they do something to it.
    #[derive(Default)]
    struct About {
        parts: usize,
        itself: bool,
    }
    impl Visitor for About {
        fn effect(&mut self, effect: &mut Effect) -> bool {
            self.parts += 1;
            !deals_damage(effect)
        }
        fn objects(&mut self, objects: &mut Objects) -> bool {
            self.itself |= *objects == Objects::This;
            true
        }
        fn ability(&mut self, _: &mut Ability) -> bool {
            false
        }
        fn amount(&mut self, _: &mut Amount) -> bool {
            false
        }
        fn condition(&mut self, _: &mut Condition) -> bool {
            false
        }
        fn filter(&mut self, _: &mut crate::target::ObjectFilter) -> bool {
            false
        }
    }
    fn deals_damage(effect: &Effect) -> bool {
        matches!(
            effect,
            Effect::DealDamage { .. }
                | Effect::DealDamageWithExcessTo { .. }
                | Effect::DealDamageToPlayerOrPlaneswalker { .. }
                | Effect::DealDamageAtOnce { .. }
        )
    }
    struct Works(bool);
    impl Visitor for Works {
        fn effect(&mut self, effect: &mut Effect) -> bool {
            let mut about = About::default();
            effect.walk(&mut about);
            self.0 |= about.parts == 1 && !about.itself;
            about.parts > 1
        }
        fn ability(&mut self, _: &mut Ability) -> bool {
            false
        }
    }
    let mut works = Works(false);
    effect.clone().walk(&mut works);
    works.0
}

/// What may pay part of `action`'s cost in place of mana, of each kind the
/// payment doesn't name already: for a cast, through the spell's
/// cost-paying keywords (as it's cast, 610.5: granted ones count); for an
/// activation, creatures tapped rather than paying its mana (602.1e).
fn keyword_payers(state: &GameState, action: &GameAction) -> Vec<KeywordPayer> {
    use crate::ability::Keyword;
    use crate::engine::tap_to_pay::{Tappable, can_tap};
    // Rule 602.1e: "for each mana in this ability's activation cost, you
    // may tap an untapped creature you control rather than pay that mana"
    // (the creatures named in `AdditionalCost::Tap`; not the source when
    // its {T} is part of the cost).
    if let GameAction::ActivateAbility {
        player,
        source,
        ability,
        payment,
        ..
    } = action
    {
        let abilities = state.abilities_of(*source);
        let Some(form) = super::activated_form_of(state, *source, abilities.get(*ability)) else {
            return vec![];
        };
        if !form.costs.contains(&Cost::MayTapCreaturesForMana)
            || payment
                .additional
                .iter()
                .any(|c| matches!(c, AdditionalCost::Tap(_)))
        {
            return vec![];
        }
        let _layers = state.layer_session();
        return state
            .permanents_controlled_by(*player)
            .into_iter()
            .filter(|p| *p != *source && can_tap(state, *player, *p, Tappable::Creature))
            .map(KeywordPayer::TapForMana)
            .collect();
    }
    let GameAction::CastSpell {
        player,
        card: crate::action::CardToPlay::Object(card),
        payment,
        ..
    } = action
    else {
        return vec![];
    };
    let (player, card) = (*player, *card);
    let as_cast = state.abilities_as_cast(card, player);
    let has = |k: Keyword| as_cast.contains(&Ability::Keyword(k));
    let named = |f: fn(&AdditionalCost) -> bool| payment.additional.iter().any(f);
    let _layers = state.layer_session();
    let mut out = vec![];
    let permanents = state.permanents_controlled_by(player);
    if has(Keyword::Convoke) && !named(|c| matches!(c, AdditionalCost::Convoke(_))) {
        out.extend(
            permanents
                .iter()
                .filter(|p| **p != card && can_tap(state, player, **p, Tappable::Creature))
                .map(|p| KeywordPayer::Convoke(*p)),
        );
    }
    if has(Keyword::Improvise) && !named(|c| matches!(c, AdditionalCost::Improvise(_))) {
        out.extend(
            permanents
                .iter()
                .filter(|p| **p != card && can_tap(state, player, **p, Tappable::Artifact))
                .map(|p| KeywordPayer::Improvise(*p)),
        );
    }
    if has(Keyword::Delve) && !named(|c| matches!(c, AdditionalCost::Delve(_))) {
        out.extend(
            state
                .player(player)
                .graveyard
                .iter()
                .filter(|c| **c != card)
                .map(|c| KeywordPayer::Delve(*c)),
        );
    }
    out
}

/// Whether paying with `a` or with `b` makes no difference: the same kind
/// of keyword payer, and for convoke creatures of the same colors (each
/// pays {1} or one mana of its color, 702.51a); any artifact tapped for
/// improvise, card exiled for delve or creature tapped rather than paying
/// an activation's mana (602.1e) pays {1}.
fn payers_interchangeable(state: &GameState, a: KeywordPayer, b: KeywordPayer) -> bool {
    match (a, b) {
        (KeywordPayer::Convoke(x), KeywordPayer::Convoke(y)) => {
            state.characteristics_arc(x).map(|c| c.colors.clone())
                == state.characteristics_arc(y).map(|c| c.colors.clone())
        }
        _ => a.same_kind(b),
    }
}

/// [`find_payment`] for the action's own Phyrexian life: its mana sources,
/// and with `keywords` what its cost-paying keywords may pay with
/// ([`keyword_payers`], tried after the mana sources).
fn find_mana_payment(
    state: &GameState,
    action: &GameAction,
    budget: usize,
    keywords: bool,
    naming: &[NamingSource],
) -> Result<GameAction, NoPayment> {
    match find_counted_payment(state, action, budget, keywords, naming, true) {
        Err(NoPayment::NoneAsCounted(_)) => {
            find_counted_payment(state, action, budget, keywords, naming, false)
        }
        found => found,
    }
}

/// [`find_mana_payment`]; `as_counted`: with only as much mana from an
/// ability that counts something ("for each creature you control") as it
/// counts now.
fn find_counted_payment(
    state: &GameState,
    action: &GameAction,
    budget: usize,
    keywords: bool,
    naming: &[NamingSource],
    as_counted: bool,
) -> Result<GameAction, NoPayment> {
    let player = action.player();
    let Some(payment) = payment_mut(&mut action.clone()).cloned() else {
        return Err(NoPayment::Settled(
            "only CastSpell, ActivateAbility, Plot, Foretell, TurnFaceUp, TakeSpecialAction, \
             Unlock, PayCost, DeclareAttackers and DeclareBlockers actions have a payment"
                .into(),
        ));
    };
    // First without any source: what fails for another reason than the
    // payment fails before the sources are listed. (Colors the action names
    // for a source count only if that isn't one of those tried here, so then
    // the sources are listed first.)
    let names_colors = payment.additional.iter().any(|c| {
        matches!(
            c,
            AdditionalCost::ManaCombination { .. } | AdditionalCost::TriggeredManaChoice { .. }
        )
    });
    let unpaid;
    if !names_colors {
        let mut a = action.clone();
        if let Some(p) = payment_mut(&mut a) {
            p.mana_sources.clear();
        }
        match without_sources(state, &a)? {
            None => return Ok(a),
            why => unpaid = why,
        }
    } else {
        unpaid = None;
    }
    // Rule 118.3: what a cost already taps or takes away can't be tapped or
    // sacrificed for mana too.
    let (tapped, taken) = tapped_and_taken(&payment.additional);
    let mut payers = if keywords {
        keyword_payers(state, action)
    } else {
        vec![]
    };
    payers.retain(|p| match p {
        KeywordPayer::Delve(card) => !taken.contains(card),
        p => !tapped.contains(&p.object()),
    });
    let mut sources = mana_sources(state, player);
    sources.retain(|m| !m.names_objects());
    retain_affordable(state, player, &mut sources);
    if !(tapped.is_empty() && taken.is_empty()) {
        sources.retain(|m| {
            let abilities = state.ability_list(m.object);
            let Some(Ability::Activated(a)) = abilities.get(m.ability) else {
                return true;
            };
            let clashes = |cost: &Cost| match cost {
                Cost::Tap => tapped.contains(&m.object),
                cost => cost.is_paid_by_its_source() && taken.contains(&m.object),
            };
            !a.costs.iter().any(clashes)
        });
    }
    // The permanent whose ability is being activated pays for it with its own
    // mana too, where that takes nothing the ability needs.
    let own = match action {
        GameAction::ActivateAbility {
            source, ability, ..
        } => Some((*source, *ability)),
        _ => None,
    };
    if let Some((source, ability)) = own {
        let form = |index: usize| {
            let abilities = state.ability_list(source);
            super::activated_form_of(state, source, abilities.get(index))
        };
        let activated = form(ability);
        sources.retain(|m| {
            m.object != source
                || m.ability != ability
                    && activated
                        .as_ref()
                        .zip(form(m.ability))
                        .is_some_and(|(its, mana)| pays_for_its_own(&mana, its))
        });
    }
    // Rules 118.9 / 601.2h: cast for an alternative cost payable only with
    // mana from certain sources ("spend only mana produced by Treasures to
    // cast it this way"): only those.
    if let Some(filter) = spend_only_mana_from(state, action) {
        sources.retain(|m| {
            state
                .objects_matching(&filter, player, None)
                .contains(&m.object)
        });
    }
    let is_land = |m: &ManaSourceOption| {
        state
            .object(m.object)
            .is_some_and(|o| o.card.types.contains(&CardType::Land))
    };
    // Sources that cost life (Fiery Islet), energy (Aether Hub) or the
    // counters stored on them come after those that don't.
    let costs_life = |m: &ManaSourceOption| {
        state.ability_list(m.object).get(m.ability).is_some_and(|a| {
            matches!(a, Ability::Activated(x) if x.costs.iter().any(|c| matches!(c, Cost::PayLife(_) | Cost::PayEnergy(_) | Cost::PayEnergyAmount(_) | Cost::RemoveXCounters(_))))
        })
    };
    // A card in hand spent for mana (Simian Spirit Guide) comes last.
    let from_hand = |m: &ManaSourceOption| {
        state
            .object(m.object)
            .is_some_and(|o| matches!(o.zone, crate::zone::Zone::Hand(_)))
    };
    // So does the permanent whose ability is being activated.
    let itself = |m: &ManaSourceOption| own.is_some_and(|(source, _)| m.object == source);
    // Among sources alike in that, those whose mana the player's other cards
    // can best do without come first.
    let casting = match action {
        GameAction::CastSpell { card, .. } => card.object(),
        _ => None,
    };
    let tier = |m: &ManaSourceOption| (from_hand(m), itself(m), !is_land(m), costs_life(m));
    sources.sort_by_key(tier);
    // (Those chosen are still activated in the order they're listed.)
    let listed: Vec<(ObjectId, usize)> = sources.iter().map(|m| (m.object, m.ability)).collect();
    let others = OtherCosts::new(state, player, casting, &sources);
    let order = others.as_ref().map_or(vec![], OtherCosts::order);
    let place = |m: &ManaSourceOption| order.iter().position(|o| *o == m.object);
    sources.sort_by_key(|m| (tier(m), place(m)));

    // A mana ability paid with counters of its permanent, and not {T}, may
    // be activated again and again (rule 605.3a): a candidate each time. Ten
    // is more than a cost is likely to ask of one permanent, and keeps the
    // combinations few.
    let again: Vec<ManaSourceOption> = sources
        .iter()
        .flat_map(|m| std::iter::repeat_n(m.clone(), extra_activations(state, m).min(9)))
        .collect();
    sources.extend(again);
    // Last, those whose costs name objects, with the objects.
    let plain = sources.len();
    sources.extend(naming.iter().map(|n| n.option.clone()));
    let own_x = |i: usize| {
        i.checked_sub(plain)
            .map_or(0, |n| naming.get(n).map_or(0, |n| n.x))
    };

    let with_sources =
        |chosen: Vec<ManaSource>, combos: Vec<AdditionalCost>| -> Option<GameAction> {
            let mut a = action.clone();
            let payment = payment_mut(&mut a)?;
            payment.mana_sources = chosen;
            // Rule 106.1a: the colors of the "any combination" sources tried
            // here (those the action names itself, such as the mana ability
            // being activated, are kept).
            payment.additional.retain(|c| match c {
                AdditionalCost::ManaCombination {
                    source, ability, ..
                } => !sources
                    .iter()
                    .any(|m| m.object == *source && m.ability == *ability),
                AdditionalCost::ManaAbilityX {
                    source, ability, ..
                } => !sources
                    .iter()
                    .any(|m| m.object == *source && m.ability == *ability),
                AdditionalCost::TriggeredManaChoice { source, .. } => {
                    !sources.iter().any(|m| m.object == *source)
                }
                _ => true,
            });
            payment.additional.extend(combos);
            // Rule 605.3b: a source that chooses objects as it resolves
            // chooses as many as it can (the most mana), unless the action
            // names its choice.
            for m in &payment.mana_sources.clone() {
                let Some(option) = sources
                    .iter()
                    .find(|o| o.object == m.source && o.ability == m.ability)
                else {
                    continue;
                };
                let named = payment.additional.iter().any(|c| {
                    matches!(c, AdditionalCost::ManaAbilityChoice { source, ability, .. }
                        if *source == m.source && *ability == m.ability)
                });
                if !option.choices.is_empty() && !named {
                    payment.additional.push(AdditionalCost::ManaAbilityChoice {
                        source: m.source,
                        ability: m.ability,
                        objects: option
                            .choices
                            .iter()
                            .copied()
                            .take(option.choice_count as usize)
                            .collect(),
                    });
                }
            }
            Some(a)
        };
    let unpaid = match unpaid {
        Some(why) => why,
        None => {
            let a = with_sources(vec![], vec![]).expect("checked above");
            match without_sources(state, &a)? {
                None => return Ok(a),
                Some(why) => why,
            }
        }
    };

    // The candidates: the mana sources, then the keyword payers (index
    // `sources.len() + i` is `payers[i]`), so mana pays first.
    let n = sources.len() + payers.len();
    let payer = |i: usize| i.checked_sub(sources.len()).map(|p| payers[p]);
    // Rules 602.2b / 702.51a / 702.126a / 602.1e: a permanent is tapped
    // once. Two candidates that both tap the same permanent (two of its mana
    // abilities with {T}, or a {T} mana ability and convoke, improvise or
    // tapping it rather than paying an activation's mana)
    // can't both be paid: such a combination is refused, so it isn't tried.
    let taps: Vec<Option<ObjectId>> = (0..n)
        .map(|i| match payer(i) {
            None => {
                let m = &sources[i];
                state
                    .ability_list(m.object)
                    .get(m.ability)
                    .is_some_and(
                        |a| matches!(a, Ability::Activated(x) if x.costs.contains(&Cost::Tap)),
                    )
                    .then_some(m.object)
            }
            Some(
                KeywordPayer::Convoke(o) | KeywordPayer::Improvise(o) | KeywordPayer::TapForMana(o),
            ) => Some(o),
            Some(KeywordPayer::Delve(_)) => None,
        })
        .collect();
    // Interchangeable sources (several Treasures): which of them pays, and
    // which of them makes which color, doesn't change the payment, so only
    // the first ones of each class are tried, with their colors in one
    // order. Each skipped candidate has an equivalent tried before it, so
    // the first that works is the same, found in far fewer tries. Not a
    // candidate that taps a permanent another candidate taps too: which of
    // those is chosen decides what else may be (two lands alike, each with
    // a {T} ability for {W} and one for {U}, pay {W}{U} only one for each);
    // such permanents are interchangeable as wholes instead (below).
    let shares_tap =
        |i: usize| taps[i].is_some_and(|o| (0..n).any(|j| j != i && taps[j] == Some(o)));
    let class: Vec<usize> = (0..n)
        .map(|i| {
            if shares_tap(i) {
                return i;
            }
            (0..i)
                .find(|&j| {
                    !shares_tap(j)
                        && match (payer(i), payer(j)) {
                            (None, None) => {
                                own_x(i) == own_x(j)
                                    && interchangeable(state, &sources[i], &sources[j])
                            }
                            (Some(a), Some(b)) => payers_interchangeable(state, a, b),
                            _ => false,
                        }
                })
                .unwrap_or(i)
        })
        .collect();
    // The permanents tapped by several candidates, each with its
    // candidates in order, and the class of each: the first one before it
    // whose candidates are interchangeable with its own, one for one. Of
    // permanents alike, which one is tapped which way doesn't change the
    // payment: their choices are tried in one order (each one's choice, as
    // the position among its candidates, at least the next one's; none is
    // 0).
    let mut tapped_by_several: Vec<Vec<usize>> = vec![];
    for i in (0..n).filter(|&i| shares_tap(i)) {
        match tapped_by_several.iter_mut().find(|g| taps[g[0]] == taps[i]) {
            Some(g) => g.push(i),
            None => tapped_by_several.push(vec![i]),
        }
    }
    let alike = |a: &[usize], b: &[usize]| {
        a.len() == b.len()
            && a.iter().zip(b).all(|(&i, &j)| match (payer(i), payer(j)) {
                (None, None) => {
                    own_x(i) == own_x(j) && interchangeable(state, &sources[i], &sources[j])
                }
                (Some(x), Some(y)) => payers_interchangeable(state, x, y),
                _ => false,
            })
    };
    let permanent_class: Vec<usize> = (0..tapped_by_several.len())
        .map(|a| {
            (0..a)
                .find(|&b| alike(&tapped_by_several[a], &tapped_by_several[b]))
                .unwrap_or(a)
        })
        .collect();
    let mut ways: Vec<Vec<ManaWay>> = sources
        .iter()
        .enumerate()
        .map(|(i, m)| ways_of(state, player, m, own_x(i)))
        .collect();
    // A cost is determined before the mana abilities are activated (rules
    // 601.2f-g, 602.2b, 508.1h-i, 118.12), so sources whose mana can't pay it
    // aren't tried. For each candidate, the mana each of its ways makes, if
    // its text says so.
    let units = &state.player(player).mana_pool.units;
    let restricted: Vec<Option<ManaUnit>> = units
        .iter()
        .map(|u| u.restriction.is_some().then(|| u.clone()))
        .chain(sources.iter().map(|m| {
            let abilities = state.ability_list(m.object);
            let Some(Ability::Activated(a)) = abilities.get(m.ability) else {
                return None;
            };
            restricted_mana(state, player, m.object, a)
        }))
        .collect();
    let mut cost = unpaid.mana.filter(|cost| cost.fewest() > 0);
    if cost.is_some() && restricted.iter().any(Option::is_some) {
        let asked = restricted.iter().flatten().cloned().collect();
        let a = with_sources(vec![], vec![]).expect("checked above");
        cost = with_unpaid(asked, || crate::apply(state, a, &ApplyFlags::NONE)).1;
    }
    // Rule 106.6: what mana may be spent on by its restriction: of those in
    // the pool, then those each source makes.
    let mut usable = cost.iter().flat_map(|cost| cost.usable.clone());
    let limits: Vec<MaySpend> = restricted
        .iter()
        .map(|unit| match unit {
            Some(_) if !usable.next().unwrap_or(true) => UnpaidMana::UNUSABLE,
            _ => UnpaidMana::ANY,
        })
        .collect();
    let (of_pool, of_sources) = limits.split_at(units.len());
    let as_said = cost.is_none() || only_makes_what_it_says(state);
    let adds = match as_said {
        false => adds_to_tapping(state),
        true => Some(vec![]),
    };
    let cost = cost.filter(|_| adds.is_some());
    let adds = adds.unwrap_or_default();
    // Rule 106.12b: what replaces the mana of each, and what replaces any
    // its player adds.
    let replaced = cost.is_some() && !as_said;
    let changes: Vec<Vec<ManaChange>> = sources
        .iter()
        .zip(&taps)
        .map(|(m, tapped)| match replaced {
            true => mana_changes(state, m.object, player, tapped.is_some()),
            false => vec![],
        })
        .collect();
    let changes_added: Vec<Vec<ManaChange>> = sources
        .iter()
        .map(|m| match replaced && !adds.is_empty() {
            true => mana_changes(state, m.object, player, false),
            false => vec![],
        })
        .collect();
    let counting = match cost.is_some() && as_counted {
        true => sources.as_slice(),
        false => &[],
    };
    let counted = CountedMana::new(state, counting, &payers, &adds);
    let counts: Vec<bool> = sources.iter().map(|m| counts_for_mana(state, m)).collect();
    // Of a source's ways, one of those that pay alike: which color its mana
    // is doesn't matter where neither the cost nor another source's asks for
    // that color.
    if let Some(cost) = &cost
        && adds.is_empty()
    {
        let asked = asked_by_sources(state, player, &sources);
        for (i, m) in sources
            .iter()
            .enumerate()
            .filter(|(i, _)| changes[*i].is_empty())
        {
            let asked_of = match of_sources[i] {
                UnpaidMana::UNUSABLE => 0,
                _ => cost.asks(),
            };
            let mut seen = vec![];
            ways[i].retain(|way| {
                let pays = mana_made(state, m, way, &[], None)
                    .and_then(|kinds| kinds.into_iter().collect::<Option<Vec<ManaType>>>());
                let triggered =
                    |c: &AdditionalCost| matches!(c, AdditionalCost::TriggeredManaChoice { .. });
                let Some(kinds) = pays.filter(|_| !way.named.iter().any(triggered)) else {
                    return true;
                };
                let mut pays: Vec<(MaySpend, MaySpend)> = kinds
                    .into_iter()
                    .map(|kind| {
                        let itself = UnpaidMana::only_as(kind);
                        (cost.may_spend(kind, m.snow) & asked_of, itself & asked)
                    })
                    .collect();
                pays.sort_unstable();
                let new = !seen.contains(&pays);
                seen.push(pays);
                new
            });
        }
    }
    let plain_way = ManaWay {
        mana_choice: None,
        named: vec![],
    };
    // (A combination with no color to name is tried as it is.)
    let way = |i: usize, c: usize| ways[i].get(c).unwrap_or(&plain_way);
    let options = |i: usize| match payer(i) {
        None => ways[i].len().max(1),
        Some(_) => 1,
    };
    // The mana sources among these candidates, each with the way chosen, in
    // the order they're activated.
    let turn: Vec<usize> = sources
        .iter()
        .map(|m| {
            let at = listed.iter().position(|l| *l == (m.object, m.ability));
            at.unwrap_or(listed.len())
        })
        .collect();
    let activated = |combo: &[usize], choices: &[usize]| {
        let chosen = combo.iter().copied().zip(choices.iter().copied());
        let mut chosen: Vec<(usize, usize)> = chosen.filter(|(i, _)| *i < turn.len()).collect();
        chosen.sort_by_key(|(i, _)| (*i >= plain, turn[*i]));
        chosen
    };
    // The action paid with these candidates, each in the way chosen.
    let paying = |combo: &[usize], choices: &[usize]| {
        let activated = activated(combo, choices);
        let chosen: Vec<ManaSource> = activated
            .iter()
            .map(|&(i, c)| {
                ManaSource::new(sources[i].object, sources[i].ability, way(i, c).mana_choice)
                    .paying(
                        i.checked_sub(plain)
                            .map_or(vec![], |n| naming[n].costs.clone()),
                    )
            })
            .collect();
        let mut combos: Vec<AdditionalCost> = activated
            .iter()
            .flat_map(|&(i, c)| way(i, c).named.clone())
            .collect();
        // The keyword payers chosen, one cost per keyword.
        let paying: Vec<KeywordPayer> = combo.iter().filter_map(|&i| payer(i)).collect();
        for (kind, cost) in [
            (
                KeywordPayer::Convoke(ObjectId(0)),
                AdditionalCost::Convoke as fn(Vec<ObjectId>) -> AdditionalCost,
            ),
            (
                KeywordPayer::Improvise(ObjectId(0)),
                AdditionalCost::Improvise,
            ),
            (KeywordPayer::Delve(ObjectId(0)), AdditionalCost::Delve),
            (KeywordPayer::TapForMana(ObjectId(0)), AdditionalCost::Tap),
        ] {
            let ids: Vec<ObjectId> = paying
                .iter()
                .filter(|p| p.same_kind(kind))
                .map(|p| p.object())
                .collect();
            if !ids.is_empty() {
                combos.push(cost(ids));
            }
        }
        with_sources(chosen, combos).expect("checked above")
    };
    // The mana each takes itself (rule 602.2b).
    let takes: Vec<usize> = (0..n)
        .map(|i| {
            let m = sources.get(i)?;
            let abilities = state.ability_list(m.object);
            let Some(Ability::Activated(a)) = abilities.get(m.ability) else {
                return None;
            };
            // Rule 107.3a: and the X announced.
            let xs = |c: &Cost| match c {
                Cost::Mana(mana) => mana.x_count() * own_x(i),
                _ => 0,
            };
            let x: u32 = a.costs.iter().map(xs).sum();
            Some(least_mana_to_activate(state, player, m.object, a) + x as usize)
        })
        .map(Option::unwrap_or_default)
        .collect();
    // Whether its text doesn't say how much it makes.
    let unsaid = std::cell::RefCell::new(vec![false; n]);
    let makes: Vec<Vec<Option<Vec<MaySpend>>>> = (0..n)
        .map(|i| {
            (0..options(i))
                .map(|c| match (&cost, payer(i)) {
                    (None, _) => None,
                    (Some(cost), None) => {
                        let (m, way) = (&sources[i], way(i, c));
                        let counted = as_counted.then_some(&counted);
                        let kinds = mana_made(state, m, way, &changes[i], counted);
                        let kinds = match (kinds, type_made(state, m, way)) {
                            (Some(kinds), _) => kinds,
                            // Rule 106.1: however much it makes, it's all of
                            // one type, unless something changes it, which
                            // can go by how much it is (106.12b).
                            (None, Some(kind)) if changes[i].is_empty() => {
                                unsaid.borrow_mut()[i] = true;
                                vec![Some(kind); cost.most() + takes.iter().sum::<usize>()]
                            }
                            (None, _) => return None,
                        };
                        let mut made =
                            may_be_spent(&kinds, &changes[i], way.mana_choice, cost, m.snow);
                        made.iter_mut().for_each(|mana| *mana &= of_sources[i]);
                        // (What replaces its mana may change the type.)
                        let known = changes[i].is_empty().then_some(&kinds[..]);
                        let tapped = taps[i].is_some();
                        let more =
                            most_added_to_tapping(state, &adds, player, m.object, tapped, known)?;
                        // (It's snow mana if the source adding it is.)
                        made.extend(may_be_spent(&more, &changes_added[i], None, cost, true));
                        Some(made)
                    }
                    // Each pays for one mana at most: generic mana, or
                    // for convoke one of the creature's colors (702.51a).
                    (Some(_), Some(KeywordPayer::Convoke(creature))) => {
                        let creature = state.characteristics_arc(creature);
                        let colors = creature.iter().flat_map(|c| &c.colors);
                        let colors = colors.map(|c| ManaType::from_color(*c));
                        let pays = colors.map(UnpaidMana::only_as);
                        Some(vec![pays.fold(UnpaidMana::GENERIC, |all, one| all | one)])
                    }
                    (Some(_), Some(_)) => Some(vec![UnpaidMana::GENERIC]),
                })
                .collect()
        })
        .collect();
    // The mana of any of its ways at once.
    let could_make: Vec<Option<Vec<MaySpend>>> = makes
        .iter()
        .map(|ways| {
            let mut ways = ways.iter();
            let first = ways.next()?.clone()?;
            ways.try_fold(first, |all, way| Some(either(all, way.as_ref()?)))
        })
        .collect();
    let floating: Vec<MaySpend> = cost.as_ref().map_or(vec![], |cost| {
        let spent = units.iter().map(|u| cost.may_spend(u.kind, u.snow));
        spent
            .zip(of_pool)
            .map(|(mana, limit)| mana & limit)
            .collect()
    });
    // Whether these candidates, those from `chosen` on in the way chosen and
    // the others in any, could make the mana.
    let enough = |combo: &[usize], choices: &[usize], chosen: usize| {
        let Some(cost) = &cost else {
            return true;
        };
        let mut mana = floating.clone();
        let mut made_and_taken = vec![];
        for (p, (&i, &c)) in combo.iter().zip(choices).enumerate() {
            let made = if p < chosen {
                &could_make[i]
            } else {
                &makes[i][c]
            };
            let Some(made) = made else {
                return true;
            };
            mana.extend(made);
            if payer(i).is_none() {
                made_and_taken.push((made.len(), takes[i]));
            }
        }
        let first = combo.iter().map(|&i| takes[i]).sum();
        activated_in_turn(floating.len(), made_and_taken)
            && cost.could_be_paid_with(&mana, &[], 0, first)
    };
    // What pays only when nothing else does: counters stored for it, and
    // sources whose text doesn't say how much they make, since those would be
    // tried with every set of others before a larger set that pays alone.
    let last_resort: Vec<bool> = (0..n)
        .map(|i| {
            let stored = sources.get(i).is_some_and(|m| {
                let abilities = state.ability_list(m.object);
                matches!(abilities.get(m.ability), Some(Ability::Activated(a))
                    if a.costs.iter().any(|c| matches!(c, Cost::RemoveXCounters(_))))
            });
            stored || (cost.is_some() && (could_make[i].is_none() || unsaid.borrow()[i]))
        })
        .collect();
    let with_last_resort = std::cell::Cell::new(false);
    let out_of_reach = |i: usize| last_resort[i] && !with_last_resort.get();
    // Whether these candidates could with `more` of those after the last.
    let could_be_enough = |combo: &[usize], more: usize| {
        let Some(cost) = &cost else {
            return true;
        };
        let first = combo.iter().map(|&i| takes[i]).sum();
        let mut mana = floating.clone();
        for &i in combo {
            match &could_make[i] {
                Some(made) => mana.extend(made),
                None => return true,
            }
        }
        // What each of the others could make, a permanent tapped once.
        let mut others: Vec<(Option<ObjectId>, Vec<MaySpend>)> = vec![];
        for i in combo.last().map_or(0, |last| last + 1)..n {
            if out_of_reach(i) {
                continue;
            }
            if taps[i].is_some() && combo.iter().any(|&j| taps[j] == taps[i]) {
                continue;
            }
            let Some(made) = &could_make[i] else {
                return more > 0 || cost.could_be_paid_with(&mana, &[], 0, first);
            };
            let same =
                |(tapped, _): &&mut (Option<ObjectId>, _)| tapped.is_some() && *tapped == taps[i];
            match others.iter_mut().find(same) {
                Some((_, other)) => *other = either(std::mem::take(other), made),
                None => others.push((taps[i], made.clone())),
            }
        }
        let mut most: Vec<usize> = others.iter().map(|(_, made)| made.len()).collect();
        most.sort_unstable_by(|a, b| b.cmp(a));
        let others: Vec<MaySpend> = others.into_iter().flat_map(|(_, made)| made).collect();
        cost.could_be_paid_with(&mana, &others, most.iter().take(more).sum(), first)
    };
    // Whether to go on with these candidates, `more` of those after the last
    // to come.
    let goes_on = |combo: &[usize], more: usize| {
        let Some((&last, before)) = combo.split_last() else {
            return could_be_enough(combo, more);
        };
        if out_of_reach(last) {
            return false;
        }
        // A class's later members only with all its earlier ones.
        if (0..last).any(|m| class[m] == class[last] && !before.contains(&m)) {
            return false;
        }
        if taps[last].is_some() && before.iter().any(|&i| taps[i] == taps[last]) {
            return false;
        }
        // A permanent's choice, once it's settled.
        let choice = |a: usize| {
            let group = &tapped_by_several[a];
            match group.iter().position(|i| combo.contains(i)) {
                Some(p) => Some(p + 1),
                None => (more == 0 || group.iter().all(|&i| i <= last)).then_some(0),
            }
        };
        (0..tapped_by_several.len()).all(|b| {
            (0..b)
                .rev()
                .find(|&a| permanent_class[a] == permanent_class[b])
                .and_then(|a| choice(a).zip(choice(b)))
                .is_none_or(|(a, b)| a >= b)
        }) && could_be_enough(combo, more)
    };
    // What gives up more than a land or an artifact tapped for its mana.
    let dear = |i: usize| {
        let abilities = sources.get(i).map(|m| state.ability_list(m.object));
        let ability = abilities.as_ref().and_then(|a| a.get(sources[i].ability));
        let only_taps = matches!(ability, Some(Ability::Activated(a))
            if a.costs.iter().all(|c| matches!(c, Cost::Tap | Cost::Mana(_))));
        !only_taps || {
            let chars = state.characteristics_arc(sources[i].object);
            chars.is_none_or(|c| c.types.contains(&CardType::Creature))
        }
    };
    let dear: Vec<bool> = (0..n).map(dear).collect();
    // The best payment found so far, by what it takes from the other costs
    // and how many dear sources it uses, and how many more to look at.
    let best: std::cell::RefCell<Option<(Missed, usize, GameAction)>> =
        std::cell::RefCell::new(None);
    let mut looks = budget / 10;
    // (No source at all was tried above.)
    let mut tried = 1;
    let mut last_error = None;
    let mut try_ways = |combo: &[usize]| {
        if with_last_resort.get() && !combo.iter().any(|&i| last_resort[i]) {
            return None;
        }
        let spent = || -> Vec<ObjectId> {
            let of = |i: &usize| sources.get(*i).map(|m| m.object);
            combo.iter().filter_map(of).collect()
        };
        let missed = || {
            others
                .as_ref()
                .map_or(Missed::default(), |o| o.missed(&spent()))
        };
        let dears = combo.iter().filter(|i| dear[**i]).count();
        if let Some((least, fewest, found)) = &*best.borrow() {
            looks = looks.saturating_sub(1);
            if looks == 0 {
                return Some(Ok(found.clone()));
            }
            if dears > *fewest || missed() >= *least {
                return None;
            }
        }
        // Every assignment of colors to the "any color" sources in `combo`,
        // the first one's changing first; within a class, each source's at
        // least the next one's.
        let k = combo.len();
        let from = |p: usize, choices: &[usize]| {
            let later = (p + 1..k).filter(|&q| class[combo[q]] == class[combo[p]]);
            let least = later.map(|q| choices[q]).max().unwrap_or(0);
            least..options(combo[p])
        };
        let goes_on = |choices: &[usize], chosen: usize| enough(combo, choices, chosen);
        let found = first_choice(&mut vec![0; k], k, &from, &goes_on, &mut |choices| {
            tried += 1;
            if tried > budget {
                return Some(Err(NoPayment::NoneFound(tr!("auto-pay-too-many-ways"))));
            }
            let candidate = paying(combo, choices);
            match crate::apply(state, candidate.clone(), &ApplyFlags::NONE) {
                Ok(_) => return Some(Ok(candidate)),
                Err(
                    e @ (InvalidAction::CannotPayCost { .. } | InvalidAction::AlreadyTapped { .. }),
                ) => last_error = Some(e),
                // Without sources the only problem was the payment, so it's
                // one of these that can't be activated (a creature that came
                // under your control this turn, 302.6).
                Err(_) => {}
            }
            // Which mana pays for a source that costs mana goes by which is
            // there as it's activated (605.3a), and what one counts by what
            // the others did.
            let activated = activated(combo, choices);
            let costs: Vec<(usize, (usize, usize))> = activated
                .iter()
                .map(|&(i, c)| (takes[i], (class[i], c)))
                .collect();
            let counting: Vec<bool> = activated.iter().map(|&(i, _)| counts[i]).collect();
            let recounted = counting_last_or_first(&candidate, &counting);
            let reordered = sources_reordered(candidate, &costs);
            reordered.chain(recounted).find_map(|candidate| {
                tried += 1;
                let paid = crate::apply(state, candidate.clone(), &ApplyFlags::NONE);
                paid.is_ok().then_some(Ok(candidate))
            })
        });
        match found? {
            Ok(found) => {
                let missed = missed();
                if missed == Missed::default() {
                    return Some(Ok(found));
                }
                *best.borrow_mut() = Some((missed, dears, found));
                None
            }
            Err(none) => Some(best.take().map_or(Err(none), |(_, _, found)| Ok(found))),
        }
    };
    for with_them in [false, true] {
        if with_them && !last_resort.contains(&true) {
            break;
        }
        with_last_resort.set(with_them);
        for k in 1..=n {
            if let Some(found) = first_combination(n, k, &goes_on, &mut try_ways) {
                return found;
            }
            if let Some((_, _, found)) = best.take() {
                return Ok(found);
            }
        }
    }
    // The reason to give is that of everything at once: each source, a
    // permanent tapped by several of them for the last of those.
    let all: Vec<usize> = (0..n)
        .filter(|&i| taps[i].is_none() || (i + 1..n).all(|j| taps[j] != taps[i]))
        .collect();
    let last_ways: Vec<usize> = all.iter().map(|&i| options(i) - 1).collect();
    let last_error = match crate::apply(state, paying(&all, &last_ways), &ApplyFlags::NONE) {
        Err(e @ (InvalidAction::CannotPayCost { .. } | InvalidAction::AlreadyTapped { .. })) => e,
        _ => last_error.unwrap_or(unpaid.why),
    };
    let unsure = as_counted && counted.unsure.get();
    let none = match unsure {
        true => NoPayment::NoneAsCounted,
        false => NoPayment::NoneFound,
    };
    Err(none(last_error.to_string()))
}

/// What the player's sources could make for the other costs they may want to
/// pay ([`mana_still_needed`]). Which of them pay the cost at hand is the
/// player's to choose (rule 601.2g): best those the others miss least.
struct OtherCosts {
    /// Each object with what it makes at once (indices of `made`).
    objects: Vec<(ObjectId, Vec<usize>)>,
    /// For each object, whether all its mana can be spent on anything, and
    /// how many types it makes.
    preferred: Vec<(bool, usize)>,
    /// The colors each object could make.
    colors: Vec<Vec<ManaType>>,
    /// How much all of them make at once.
    made: usize,
    /// The mana of certain types all the costs need together, but for the
    /// sources' own abilities, by what could be it.
    typed: Vec<Vec<bool>>,
    /// All that each cost needs, of those that could be paid.
    costs: Vec<Vec<Vec<bool>>>,
    /// The same of the sources' own abilities, each with its source.
    of_sources: Vec<(ObjectId, Vec<Vec<bool>>)>,
}

/// What a payment takes from the other costs: how many could be paid and
/// can't be any more; how many of the sources' own abilities; and how much
/// mana of certain types the costs lack, all together.
type Missed = (usize, usize, usize);

impl OtherCosts {
    /// `None` when it makes no difference which source pays.
    fn new(
        state: &GameState,
        player: PlayerId,
        casting: Option<ObjectId>,
        sources: &[ManaSourceOption],
    ) -> Option<OtherCosts> {
        // Every mana each object could make, and those each mana it makes at
        // once could be.
        let mut units: Vec<ManaUnit> = vec![];
        let mut objects: Vec<(ObjectId, Vec<Vec<usize>>)> = vec![];
        for m in sources {
            let at = objects.iter().position(|(o, _)| *o == m.object);
            let at = at.unwrap_or_else(|| {
                objects.push((m.object, vec![]));
                objects.len() - 1
            });
            let abilities = state.ability_list(m.object);
            let Some(Ability::Activated(ability)) = abilities.get(m.ability) else {
                continue;
            };
            let plain = restricted_mana(state, player, m.object, ability)
                .unwrap_or(ManaUnit::plain(ManaType::Colorless));
            let fixed = m.produces.iter().map(|kind| vec![*kind]);
            let of_choice = match m.options.is_empty() {
                true => 0,
                false => m.combination.max(1) as usize,
            };
            let chosen = std::iter::repeat_n(m.options.clone(), of_choice);
            let made: Vec<Vec<ManaType>> = fixed.chain(chosen).collect();
            // Rule 602.2b: less what it takes itself, but for one: it turns
            // other mana into that.
            let takes = least_mana_to_activate(state, player, m.object, ability);
            let takes = takes.min(made.len().saturating_sub(1));
            for (n, kinds) in made.into_iter().skip(takes).enumerate() {
                if objects[at].1.len() <= n {
                    objects[at].1.push(vec![]);
                }
                for kind in kinds {
                    let unit = ManaUnit {
                        kind,
                        snow: m.snow,
                        ..plain.clone()
                    };
                    objects[at].1[n].push(units.len());
                    units.push(unit);
                }
            }
        }
        // What tells an object's mana from another's.
        type Look = Vec<Vec<(ManaType, bool, bool)>>;
        let look = |(_, made): &(ObjectId, Vec<Vec<usize>>)| -> Look {
            let of = |i: &usize| {
                let u = &units[*i];
                (u.kind, u.snow, u.restriction.is_some())
            };
            made.iter().map(|m| m.iter().map(of).collect()).collect()
        };
        let looks: Vec<Look> = objects.iter().map(look).collect();
        let restricted = |look: &Look| look.iter().flatten().any(|m| m.2);
        if looks.iter().all(|l| *l == looks[0] && !restricted(l)) {
            return None;
        }
        let types = |look: &Look| -> Vec<ManaType> {
            let made = |kind: &ManaType| look.iter().flatten().any(|m| m.0 == *kind);
            ManaType::ALL.iter().copied().filter(made).collect()
        };
        let preferred = looks.iter().map(|l| (!restricted(l), types(l).len()));
        let preferred = preferred.collect();
        let of_color = |l| types(l).into_iter().filter(|t| *t != ManaType::Colorless);
        let colors = looks.iter().map(|l| of_color(l).collect()).collect();
        let made: Vec<&Vec<usize>> = objects.iter().flat_map(|(_, made)| made).collect();
        let of_made = |pays: Vec<bool>| -> Vec<bool> {
            made.iter().map(|m| m.iter().any(|i| pays[*i])).collect()
        };
        let (mut typed, mut costs, mut of_sources) = (vec![], vec![], vec![]);
        for cost in mana_still_needed(state, player, casting, &units) {
            let of_types: Vec<Vec<bool>> = cost.typed.into_iter().map(of_made).collect();
            let own = cost.ability_of;
            let own = own.filter(|own| objects.iter().any(|(o, _)| o == own));
            if own.is_none() {
                typed.extend(of_types.iter().cloned());
            }
            let any = std::iter::repeat_n(of_made(cost.any), cost.generic);
            let all: Vec<Vec<bool>> = of_types.into_iter().chain(any).collect();
            if KeptMana::new(&all, made.len()).met() < all.len() {
                continue;
            }
            match own {
                Some(own) => of_sources.push((own, all)),
                None => costs.push(all),
            }
        }
        let count = made.len();
        let mut next = 0;
        let mut its = |made: Vec<Vec<usize>>| {
            next += made.len();
            (next - made.len()..next).collect()
        };
        Some(OtherCosts {
            objects: objects
                .into_iter()
                .map(|(o, made)| (o, its(made)))
                .collect(),
            preferred,
            colors,
            made: count,
            typed,
            costs,
            of_sources,
        })
    }

    /// The objects in the order to spend their mana: each time the one that
    /// takes the least of what the other costs need together; then one whose
    /// mana can be spent on some things only; then the one whose colors the
    /// most others make, for what isn't known to be needed yet; then the one
    /// that could pay the least of it.
    fn order(&self) -> Vec<ObjectId> {
        let mut kept = KeptMana::new(&self.typed, self.made);
        let serves = |mana: &[usize]| {
            let could = |need: &&Vec<bool>| mana.iter().any(|m| need[*m]);
            self.typed.iter().filter(could).count()
        };
        let mut left: Vec<usize> = (0..self.objects.len()).collect();
        // Of the color fewest others make, how many do.
        let others = |i: usize, left: &[usize]| {
            let make = |color: &ManaType| {
                let makes = |&&o: &&usize| o != i && self.colors[o].contains(color);
                left.iter().filter(makes).count()
            };
            self.colors[i].iter().map(make).min().unwrap_or(usize::MAX)
        };
        let mut order = vec![];
        while !left.is_empty() {
            let next = (0..left.len())
                .min_by_key(|&i| {
                    let i = left[i];
                    let mana = &self.objects[i].1;
                    let others = std::cmp::Reverse(others(i, &left));
                    let (unrestricted, types) = self.preferred[i];
                    let needed = kept.needed(mana);
                    (needed, unrestricted, others, serves(mana), types)
                })
                .expect("not empty");
            let (object, mana) = &self.objects[left.remove(next)];
            kept.spend_all(mana);
            order.push(*object);
        }
        order
    }

    /// What spending the mana of these objects takes from the other costs.
    fn missed(&self, spent: &[ObjectId]) -> Missed {
        let its = self.objects.iter().filter(|(o, _)| spent.contains(o));
        let mana: Vec<usize> = its.flat_map(|(_, mana)| mana).copied().collect();
        let lacks = |cost: &[Vec<bool>]| KeptMana::new(cost, self.made).needed(&mana);
        let costs = self.costs.iter().filter(|cost| lacks(cost) > 0);
        let own = self.of_sources.iter();
        let own = own.filter(|(o, cost)| spent.contains(o) || lacks(cost) > 0);
        (costs.count(), own.count(), lacks(&self.typed))
    }
}

/// Rules 605.3a / 602.2b: whether there's an order in which each source, with
/// how much mana it makes and takes, finds what it takes already in the pool,
/// which has `pool` to begin with.
fn activated_in_turn(mut pool: usize, mut made_and_taken: Vec<(usize, usize)>) -> bool {
    // Those that make as much as they take, the least taken first; then the
    // others, the most made first.
    made_and_taken.sort_by_key(|&(made, taken)| match made >= taken {
        true => (false, taken),
        false => (true, usize::MAX - made),
    });
    made_and_taken.into_iter().all(|(made, taken)| {
        let enough = pool >= taken;
        pool = pool.saturating_sub(taken) + made;
        enough
    })
}

/// `action` with its mana sources in other orders: those that take mana each
/// right after others that could pay for it, beginning with each different
/// one of the others in turn. None when none takes any. `costs` has the mana
/// each source takes, and what's equal for sources that are alike.
fn sources_reordered(
    action: GameAction,
    costs: &[(usize, (usize, usize))],
) -> impl Iterator<Item = GameAction> {
    let sources = payment_mut(&mut action.clone()).map_or(vec![], |p| p.mana_sources.clone());
    let with_costs = || sources.iter().zip(costs.iter().copied());
    let (free, kinds): (Vec<ManaSource>, Vec<(usize, usize)>) = with_costs()
        .filter(|(_, (cost, _))| *cost == 0)
        .map(|(m, (_, kind))| (m.clone(), kind))
        .unzip();
    let paid_for: Vec<(ManaSource, usize)> = with_costs()
        .filter(|(_, (cost, _))| *cost > 0)
        .map(|(m, (cost, _))| (m.clone(), cost))
        .collect();
    let starts: Vec<usize> = (0..free.len())
        .filter(|&i| !paid_for.is_empty() && !kinds[..i].contains(&kinds[i]))
        .collect();
    starts.into_iter().map(move |start| {
        let mut others = free[start..].iter().chain(&free[..start]).cloned();
        let mut order = vec![];
        for (source, cost) in &paid_for {
            order.extend(others.by_ref().take(*cost));
            order.push(source.clone());
        }
        order.extend(others);
        let mut action = action.clone();
        if let Some(payment) = payment_mut(&mut action) {
            payment.mana_sources = order;
        }
        action
    })
}

/// `action` with its mana sources that count something for how much they
/// make (`counting`) activated after all the others, then before them (rule
/// 605.3a: in any order), where that changes the order.
fn counting_last_or_first(action: &GameAction, counting: &[bool]) -> Vec<GameAction> {
    if !counting.contains(&true) {
        return vec![];
    }
    let reordered = [true, false].into_iter().filter(|last| {
        // (Not when that's how they are.)
        !counting.is_sorted_by_key(|counts| counts == last)
    });
    let with_order = reordered.filter_map(|last| {
        let mut action = action.clone();
        let sources = &mut payment_mut(&mut action)?.mana_sources;
        let (counts, others): (Vec<_>, Vec<_>) = std::mem::take(sources)
            .into_iter()
            .zip(counting)
            .partition(|(_, counts)| **counts);
        let (first, then) = if last {
            (others, counts)
        } else {
            (counts, others)
        };
        sources.extend(first.into_iter().chain(then).map(|(m, _)| m));
        Some(action)
    });
    with_order.collect()
}

/// What `visit` first finds among the ways to choose a number for each
/// position, those before `chosen` still to be: each from its range, given
/// the choices for the later ones, the first position's changing first.
/// `goes_on` says whether any way with the choices made so far is to be
/// visited.
fn first_choice<T>(
    choices: &mut Vec<usize>,
    chosen: usize,
    range: &dyn Fn(usize, &[usize]) -> std::ops::Range<usize>,
    goes_on: &dyn Fn(&[usize], usize) -> bool,
    visit: &mut dyn FnMut(&[usize]) -> Option<T>,
) -> Option<T> {
    if !goes_on(choices, chosen) {
        return None;
    }
    let Some(p) = chosen.checked_sub(1) else {
        return visit(choices);
    };
    range(p, choices).find_map(|c| {
        choices[p] = c;
        first_choice(choices, p, range, goes_on, visit)
    })
}

/// What `visit` first finds among the `k`-element subsets of `0..n`, in
/// lexicographic order. `goes_on` says whether any subset that begins with
/// these is to be visited, given how many more it has.
fn first_combination<T>(
    n: usize,
    k: usize,
    goes_on: &dyn Fn(&[usize], usize) -> bool,
    visit: &mut dyn FnMut(&[usize]) -> Option<T>,
) -> Option<T> {
    fn extend<T>(
        combo: &mut Vec<usize>,
        n: usize,
        more: usize,
        goes_on: &dyn Fn(&[usize], usize) -> bool,
        visit: &mut dyn FnMut(&[usize]) -> Option<T>,
    ) -> Option<T> {
        if !goes_on(combo, more) {
            return None;
        }
        if more == 0 {
            return visit(combo);
        }
        let next = combo.last().map_or(0, |last| last + 1);
        for i in next..=n - more {
            combo.push(i);
            let found = extend(combo, n, more - 1, goes_on, visit);
            combo.pop();
            if found.is_some() {
                return found;
            }
        }
        None
    }
    extend(&mut Vec::with_capacity(k), n, k, goes_on, visit)
}

/// The mana of `a` or of `b`, whichever is needed.
fn either(mut a: Vec<MaySpend>, b: &[MaySpend]) -> Vec<MaySpend> {
    a.resize(a.len().max(b.len()), 0);
    for (a, b) in a.iter_mut().zip(b) {
        *a |= b;
    }
    a
}

/// Why an action that names no mana source couldn't be paid for.
struct Unpaid {
    why: InvalidAction,
    /// The spell's or ability's mana cost, when that's what is missing.
    mana: Option<UnpaidMana>,
}

/// Tries `action`, which names no mana source: `None` if it needs none, the
/// reason if it's the payment that's missing, and an error if it fails for
/// one no choice of sources will fix.
fn without_sources(state: &GameState, action: &GameAction) -> Result<Option<Unpaid>, NoPayment> {
    let (tried, mana) = with_unpaid(vec![], || {
        crate::apply(state, action.clone(), &ApplyFlags::NONE)
    });
    let why = match tried {
        Ok(_) => return Ok(None),
        Err(e @ (InvalidAction::CannotPayCost { .. } | InvalidAction::AlreadyTapped { .. })) => e,
        Err(e) => return Err(NoPayment::Settled(e.to_string())),
    };
    // Rules 602.2b / 601.2g-h: an activation's costs other than mana are
    // checked before its mana sources are activated, so when they can't be
    // paid, every choice of sources fails there, the same way.
    crate::engine::casting::activation_costs_before_mana(state, action)
        .map_err(|e| NoPayment::Settled(e.to_string()))?;
    Ok(Some(Unpaid { why, mana }))
}

/// Whether every mana ability in this game makes just the mana it says, now
/// and later: nothing any card does adds to it or changes it.
fn only_makes_what_it_says(state: &GameState) -> bool {
    let adds_none = |o: &crate::object::GameObject| {
        let id = o.card.oracle_id.as_ref();
        id.is_some_and(|id| state.card_table.contains(id))
            || !crate::card_table::mana_said(&*o.card).0
    };
    !state.card_table.adds_to_mana() && state.static_sources().all(adds_none)
}

/// Whether the game's card table has the definition `o` comes from (a token
/// is part of its maker's).
pub(super) fn in_table(state: &GameState, o: &crate::object::GameObject) -> bool {
    let id = o.card.oracle_id.as_ref();
    o.card.is_token || id.is_some_and(|id| state.card_table.contains(id))
}

/// Whether the ability counts something, or asks how things are, for how
/// much mana it adds.
fn counts_for_mana(state: &GameState, m: &ManaSourceOption) -> bool {
    let abilities = state.ability_list(m.object);
    let Some(Ability::Activated(a)) = abilities.get(m.ability) else {
        return false;
    };
    matches!(a.effect, Effect::If { .. })
        || a.effect.mana_produced().is_some_and(|mana| {
            matches!(mana, ManaProduce::EachColorAmong(_)) || most_mana_added(&a.effect).is_none()
        })
}

/// How much mana the abilities that count something for it make
/// ("Add {G} for each creature you control").
struct CountedMana<'a> {
    state: &'a GameState,
    /// The state with every permanent that taps for mana tapped, when that's
    /// all that paying does to it; `None` when a source or a keyword payer
    /// does something else, which could change what's counted.
    tapped: Option<GameState>,
    /// Whether what it said could be too little.
    unsure: std::cell::Cell<bool>,
}

impl<'a> CountedMana<'a> {
    fn new(
        state: &'a GameState,
        sources: &[ManaSourceOption],
        payers: &[KeywordPayer],
        adds: &[AddsToTapping],
    ) -> CountedMana<'a> {
        let ability = |m: &ManaSourceOption| match state.ability_list(m.object).get(m.ability) {
            Some(Ability::Activated(a)) => Some(a.clone()),
            _ => None,
        };
        let only_taps = |m: &ManaSourceOption| {
            ability(m).is_some_and(|a| {
                a.costs
                    .iter()
                    .all(|c| matches!(c, Cost::Tap | Cost::Mana(_)))
                    && match &a.effect {
                        Effect::If {
                            then, otherwise, ..
                        } => [Some(then), otherwise.as_ref()]
                            .into_iter()
                            .flatten()
                            .all(|e| matches!(**e, Effect::ProduceMana { .. })),
                        effect => matches!(effect, Effect::ProduceMana { .. }),
                    }
            })
        };
        let quiet = sources.iter().any(|m| counts_for_mana(state, m))
            && adds.is_empty()
            && sources.iter().all(only_taps)
            && !payers.iter().any(|p| matches!(p, KeywordPayer::Delve(_)));
        let tapped = quiet.then(|| {
            let mut s = state.clone();
            let paying = sources.iter().map(|m| m.object);
            for id in paying.chain(payers.iter().map(|p| p.object())) {
                if let Some(o) = s.object_mut(id) {
                    o.tapped = true;
                }
            }
            s
        });
        CountedMana {
            state,
            tapped,
            unsure: std::cell::Cell::new(false),
        }
    }

    /// The mana `m`'s ability adds at most as `effect`, which may do one
    /// thing or another ("If you control ..., add {C}{C}{C} instead").
    fn either(&self, m: &ManaSourceOption, effect: &Effect) -> Option<Vec<Option<ManaType>>> {
        /// Its parts, if nothing tapping for mana does changes any but by
        /// what's tapped.
        fn parts(condition: &Condition) -> Option<Vec<&Condition>> {
            match condition {
                Condition::All(all) => {
                    let each: Option<Vec<_>> = all.iter().map(parts).collect();
                    Some(each?.concat())
                }
                Condition::AmountAtLeast {
                    amount:
                        Amount::Aggregate {
                            over: Objects::Matching(f),
                            ..
                        },
                    ..
                } if f.zone == crate::target::FilterZone::Battlefield => Some(vec![condition]),
                _ => None,
            }
        }
        let Effect::If {
            condition,
            then,
            otherwise,
        } = effect
        else {
            return most_mana_added(effect);
        };
        let o = self.state.object(m.object)?;
        let holds = |s: &GameState, condition: &Condition| {
            let (by, id) = (o.controller, Some(o.id));
            crate::engine::resolve::condition_holds(s, condition, by, id, o.kicked)
        };
        match (&self.tapped, parts(condition)) {
            (Some(tapped), Some(parts)) => {
                let changes = |part: &&Condition| holds(tapped, part) != holds(self.state, part);
                if parts.iter().any(changes) {
                    return most_mana_added(effect);
                }
            }
            _ => self.unsure.set(true),
        }
        let now = holds(self.state, condition);
        match (now, otherwise) {
            (true, _) => self.either(m, then),
            (false, Some(otherwise)) => self.either(m, otherwise),
            (false, None) => Some(vec![]),
        }
    }

    /// The mana `m`'s ability makes as `mana`, one of each color among what
    /// `filter` matches (rule 106.1a).
    fn each_color(
        &self,
        m: &ManaSourceOption,
        mana: &ManaProduce,
        filter: &crate::target::ObjectFilter,
    ) -> Option<Vec<Option<ManaType>>> {
        let colors = |s: &GameState, out: &mut Vec<ManaType>| {
            s.types_produced(mana, s.object(m.object)?, &mut vec![], out);
            Some(())
        };
        let mut kinds = vec![];
        colors(self.state, &mut kinds)?;
        match &self.tapped {
            Some(tapped) if filter.zone == crate::target::FilterZone::Battlefield => {
                colors(tapped, &mut kinds)?
            }
            _ => self.unsure.set(true),
        }
        kinds.sort_unstable();
        kinds.dedup();
        Some(kinds.into_iter().map(Some).collect())
    }

    /// How much mana `m`'s ability makes as `mana`, `kind` the type chosen;
    /// `None` if its cost settles that.
    fn amount(&self, m: &ManaSourceOption, mana: &ManaProduce, kind: ManaType) -> Option<usize> {
        let on_battlefield = |filter: &crate::target::ObjectFilter| {
            filter.zone == crate::target::FilterZone::Battlefield
        };
        // `plain`: nothing changes it but what's tapped, as far as paying
        // goes.
        let (count, plain) = match mana {
            ManaProduce::Per { filter, .. } => (None, on_battlefield(filter)),
            ManaProduce::ChoiceCounted { count, .. }
            | ManaProduce::ChosenColor { count }
            | ManaProduce::CouldProduce { count, .. } => {
                let plain = matches!(
                    count,
                    Amount::Fixed(_)
                        | Amount::DevotionToChosenColor
                        | Amount::Devotion(_)
                        | Amount::Quantity {
                            of: Objects::This,
                            ..
                        }
                ) || matches!(count, Amount::Aggregate { over: Objects::Matching(f), .. }
                    if on_battlefield(f))
                    // No card is drawn to pay.
                    || *count == Amount::cards_drawn_this_turn();
                (Some(count), plain)
            }
            _ => return None,
        };
        if count.is_some_and(|count| count.once_paid_for() != *count) {
            return None;
        }
        let counted = |s: &GameState| Some(s.amount_produced(mana, kind, s.object(m.object)?));
        let now = counted(self.state)?;
        // Nothing a mana ability does changes another permanent's counters.
        if let Some(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Counters(_),
        }) = count
        {
            return Some(now);
        }
        match self.tapped.as_ref().filter(|_| plain) {
            Some(tapped) => Some(now.max(counted(tapped)?)),
            None => {
                self.unsure.set(true);
                Some(now)
            }
        }
    }
}

/// The mana activating `m` once in this way adds before anything replaces it
/// (`changes`), each with its type where that's known, if its text says how
/// much, or what it counts does (`counted`).
fn mana_made(
    state: &GameState,
    m: &ManaSourceOption,
    way: &ManaWay,
    changes: &[ManaChange],
    counted: Option<&CountedMana>,
) -> Option<Vec<Option<ManaType>>> {
    let abilities = state.ability_list(m.object);
    let Some(Ability::Activated(a)) = abilities.get(m.ability) else {
        return None;
    };
    let named = way.named.iter().find_map(|c| match c {
        AdditionalCost::ManaCombination {
            source,
            ability,
            mana,
        } if (*source, *ability) == (m.object, m.ability) => Some(mana),
        _ => None,
    });
    let produced = only_mana_produced(&a.effect);
    // None announced is 0 (107.3a).
    let x = way.named.iter().find_map(|c| match c {
        AdditionalCost::ManaAbilityX { source, ability, x }
            if (*source, *ability) == (m.object, m.ability) =>
        {
            Some(*x)
        }
        _ => None,
    });
    let with_x = produced.and_then(|mana| made_with_x(mana, x.unwrap_or(0)));
    // Rule 106.12b: the type chosen is then the one produced instead.
    let own_choice = way
        .mana_choice
        .filter(|_| !changes.iter().any(ManaChange::asks_type));
    // (In a sequence it could count what an earlier instruction found, or be
    // of a color chosen by one.)
    let alone = matches!(a.effect, Effect::ProduceMana { .. });
    let all_counted = counted;
    let counted = counted.filter(|_| alone);
    let object = state.object(m.object).filter(|_| alone);
    let most = |kind: ManaType| match (most_mana_added(&a.effect), produced, counted) {
        _ if with_x.is_some() => with_x.map(|n| n as usize),
        (Some(mana), ..) => Some(mana.len()),
        (None, Some(mana), Some(counted)) => counted.amount(m, mana, kind),
        _ => None,
    };
    match produced {
        Some(ManaProduce::Fixed(mana)) => {
            return Some(mana.iter().copied().map(Some).collect());
        }
        Some(ManaProduce::AnyCombination { .. }) if let Some(named) = named => {
            return Some(named.iter().copied().map(Some).collect());
        }
        Some(mana @ ManaProduce::EachColorAmong(filter)) if let Some(counted) = counted => {
            return counted.each_color(m, mana, filter);
        }
        // Rule 607.2d: no color chosen, no mana.
        Some(ManaProduce::ChosenColor { .. })
            if object.is_some_and(|o| o.chosen_color.is_none()) =>
        {
            return Some(vec![]);
        }
        // Rule 607.2e: what its linked ability noted.
        Some(ManaProduce::NotedType) if let Some(o) = object => {
            return Some(o.noted_mana.into_iter().map(Some).collect());
        }
        Some(ManaProduce::NotedTypeAndAmount) if let Some(o) = object => {
            return Some(o.noted_amount.iter().copied().map(Some).collect());
        }
        // One thing or another ("add {C}{C}{C} instead").
        None => {
            return match all_counted {
                Some(counted) => counted.either(m, &a.effect),
                None => most_mana_added(&a.effect),
            };
        }
        _ => {}
    }
    let chosen = object.and_then(|o| o.chosen_color);
    let kind = produced.and_then(|mana| type_of(mana, own_choice, chosen));
    let amount = match kind {
        Some(kind) => most(kind)?,
        // Whichever it is.
        None => {
            let each: Option<Vec<usize>> = ManaType::ALL.into_iter().map(most).collect();
            each?.into_iter().max().unwrap_or(0)
        }
    };
    Some(vec![kind; amount])
}

/// The one type of the mana this makes, `choice` the type its player chose
/// for it and `chosen` the color its source has chosen (rule 607.2d); `None`
/// if it can be of several, or isn't known.
fn type_of(
    mana: &ManaProduce,
    choice: Option<ManaType>,
    chosen: Option<Color>,
) -> Option<ManaType> {
    match mana {
        ManaProduce::Choice { .. }
        | ManaProduce::CouldProduce { .. }
        | ManaProduce::ChoiceOrChosenColor { .. }
        | ManaProduce::CircledColors => choice,
        ManaProduce::ChosenColor { .. } => chosen.map(ManaType::from_color),
        ManaProduce::ChoiceCounted { options, .. } => match options.as_slice() {
            [only] => Some(*only),
            _ => choice,
        },
        ManaProduce::Per { mana, .. } => Some(*mana),
        _ => None,
    }
}

/// The one type of all the mana activating `m` in this way adds before
/// anything replaces it, if that's known; how much may not be.
fn type_made(state: &GameState, m: &ManaSourceOption, way: &ManaWay) -> Option<ManaType> {
    match state.ability_list(m.object).get(m.ability) {
        Some(Ability::Activated(a)) => {
            let alone = matches!(a.effect, Effect::ProduceMana { .. });
            let object = state.object(m.object).filter(|_| alone);
            let chosen = object.and_then(|o| o.chosen_color);
            type_of(only_mana_produced(&a.effect)?, way.mana_choice, chosen)
        }
        _ => None,
    }
}

/// What `effect` produces when that's all it does with mana ("Add {C}{C}.
/// This land deals 2 damage to you.").
fn only_mana_produced(effect: &Effect) -> Option<&ManaProduce> {
    match effect {
        Effect::ProduceMana { mana, .. } => Some(mana),
        Effect::Sequence(effects) => {
            let mut about_mana = effects.iter().filter(|e| crate::card_table::mana_said(e).1);
            let only = about_mana.next()?;
            about_mana
                .next()
                .is_none()
                .then(|| only_mana_produced(only))?
        }
        _ => None,
    }
}

/// What the mana made (each with its type where that's known) may be spent
/// as to pay `cost`, once these effects have replaced it, in whichever order;
/// `choice` is the type its player chose.
fn may_be_spent(
    made: &[Option<ManaType>],
    changes: &[ManaChange],
    choice: Option<ManaType>,
    cost: &UnpaidMana,
    snow: bool,
) -> Vec<MaySpend> {
    let spent = |kind| cost.may_spend(kind, snow);
    if changes.is_empty() || made.is_empty() {
        let spent = made.iter().map(|kind| kind.map_or(UnpaidMana::ANY, spent));
        return spent.collect();
    }
    let unknown = match made.contains(&None) {
        true => &ManaType::ALL[..],
        false => &ManaType::ALL[..1],
    };
    let mut all = vec![];
    for kind in unknown {
        let made = made.iter().map(|known| known.unwrap_or(*kind)).collect();
        for mana in changed_mana(made, changes, choice) {
            let mana: Vec<MaySpend> = mana.into_iter().map(spent).collect();
            all = either(all, &mana);
        }
    }
    all
}

/// Rules 118.9 / 601.2h: the sources whose mana alone may pay for a spell
/// cast for a printed alternative cost that says so.
fn spend_only_mana_from(
    state: &GameState,
    action: &GameAction,
) -> Option<crate::target::ObjectFilter> {
    let GameAction::CastSpell {
        player,
        card,
        payment,
        ..
    } = action
    else {
        return None;
    };
    let printed = payment.alternative == Some(crate::action::AlternativeCost::Printed);
    match card {
        crate::action::CardToPlay::Object(id) => {
            crate::ability::spend_only_mana_from(&state.abilities_as_cast(*id, *player), printed)
        }
        _ => crate::ability::spend_only_mana_from(
            &super::named_card(state, *player, *card)?.abilities,
            printed,
        ),
    }
}

/// How many more times than once `m` could be activated for one payment:
/// for an ability whose only cost is counters of its permanent ("remove a
/// charge counter from this artifact: add {C}"), as often as they last.
fn extra_activations(state: &GameState, m: &ManaSourceOption) -> usize {
    let abilities = state.ability_list(m.object);
    let (Some(Ability::Activated(a)), Some(o)) = (abilities.get(m.ability), state.object(m.object))
    else {
        return 0;
    };
    // Rule 602.5b.
    let identity = state.ability_identity(m.object, m.ability);
    let allowed =
        crate::engine::casting::activations_left(state, a, m.object, m.ability, &identity)
            .map_or(usize::MAX, |n| n as usize);
    if a.once_ever || allowed <= 1 {
        return 0;
    }
    let times = |c: &Cost| match c {
        Cost::RemoveCounters { counter, count } if *count > 0 => {
            Some((o.counter(counter) / count) as usize)
        }
        _ => None,
    };
    // Any other cost ({T}, a sacrifice, mana) could be payable only once.
    let each: Option<Vec<usize>> = a.costs.iter().map(times).collect();
    each.and_then(|t| t.into_iter().min())
        .map_or(0, |n| n.min(allowed).saturating_sub(1))
}

/// The colors, among others, that the mana costs of these sources ask for
/// (rule 602.2b).
fn asked_by_sources(state: &GameState, player: PlayerId, sources: &[ManaSourceOption]) -> MaySpend {
    let mut all = 0;
    for m in sources {
        let abilities = state.ability_list(m.object);
        let Some(Ability::Activated(a)) = abilities.get(m.ability) else {
            continue;
        };
        let added = crate::engine::casting::costs_added_to_activation(state, a, player, m.object);
        for cost in a.costs.iter().chain(&added) {
            if let Cost::Mana(mana) = cost {
                all |= UnpaidMana::new(mana, 0, vec![], vec![]).asks();
            }
        }
    }
    all
}

/// Rule 118.3: leaves out the sources that cost more life, energy or counters
/// than there are, unless a source gives more of them as it makes mana.
fn retain_affordable(state: &GameState, player: PlayerId, sources: &mut Vec<ManaSourceOption>) {
    let ability_of = |m: &ManaSourceOption| match state.ability_list(m.object).get(m.ability) {
        Some(Ability::Activated(a)) => Some(a.clone()),
        _ => None,
    };
    let only_makes_mana = |m: &ManaSourceOption| {
        ability_of(m).is_some_and(|a| {
            matches!(a.effect, Effect::ProduceMana { .. })
                && !a.costs.iter().any(|c| matches!(c, Cost::PutCounter { .. }))
        })
    };
    if !sources.iter().all(only_makes_mana) {
        return;
    }
    let owner = state.player(player);
    sources.retain(|m| {
        let of = state.object(m.object);
        ability_of(m).is_some_and(|a| {
            a.costs.iter().all(|cost| match cost {
                Cost::PayLife(n) => i64::from(*n) <= i64::from(owner.life),
                Cost::PayEnergy(n) => *n <= owner.energy(),
                Cost::RemoveCounters { counter, count } => {
                    of.is_some_and(|o| *count <= o.counter(counter))
                }
                _ => true,
            })
        })
    });
}

/// Whether paying with `a` or with `b` makes no difference: the same mana
/// ability of objects equal in everything but their identity (id,
/// timestamps) and, for those that entered before this turn, on which one
/// they did; with the same characteristics and the same effects on them
/// (several Treasures, or basic lands of one type).
fn interchangeable(state: &GameState, a: &ManaSourceOption, b: &ManaSourceOption) -> bool {
    if a.ability != b.ability
        || a.options != b.options
        || a.produces != b.produces
        || a.combination != b.combination
    {
        return false;
    }
    let (Some(x), Some(y)) = (state.object(a.object), state.object(b.object)) else {
        return false;
    };
    let anonymous = |o: &crate::object::GameObject| {
        let mut o = o.clone();
        o.id = ObjectId(0);
        o.previous_id = None;
        o.timestamp = 0;
        o.counter_timestamps.clear();
        if o.zone_entered_turn != state.turn.number {
            o.zone_entered_turn = 0;
        }
        o
    };
    anonymous(x) == anonymous(y)
        && state.characteristics(a.object) == state.characteristics(b.object)
        && state
            .continuous_effects
            .iter()
            .all(|e| e.affected.contains(&a.object) == e.affected.contains(&b.object))
}
