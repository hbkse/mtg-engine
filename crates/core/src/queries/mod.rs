//! Client queries: the questions a client asks about a state to offer its
//! player the moves `apply` will accept, answered by the engine itself.
//!
//! # Design
//!
//! - **Pure functions of a state.** Each query takes `&GameState` and the
//!   inputs the client gives (a player, an object, an ability index, how a
//!   card is cast, the X announced, ...) and returns plain data. None
//!   mutates anything: [`apply`](crate::apply) stays the only way to change
//!   a game, and the public interface is `apply` plus these queries.
//! - **One code path with `apply`.** Answers are built from the rule checks
//!   `apply` itself uses (`GameState::legal_targets`, `targets_legal`,
//!   `allowed_as_cast_target`, `abilities_as_cast`, the mechanics' extension
//!   points such as `mechanics::activated_form`, `face_up_costs`,
//!   `unlock_cost`), never a re-implemented check. Where a check isn't
//!   cheaply shared, the answer is found by trying the action with `apply`
//!   on the state (which never changes its input): [`can_cast`] tries casts
//!   built the way a client builds them, [`auto_payment`] tries candidate
//!   mana sources, [`pending_cast`] tries declining, `payable` tries paying.
//!   So whenever a query says something is possible, the action it
//!   describes is accepted, and the agreement tests
//!   (`tests/cards/queries_agreement.rs`) check that over every card.
//! - **Engine types out.** Every answer is `Serialize + Deserialize +
//!   JsonSchema`, documented here and included in the generated schema
//!   (`schema/engine.schema.json`, `schema/engine.d.ts`) under `queries`.
//! - **Exhaustive.** Matches over engine enums a client must handle (a
//!   decision, an effect choice, a cost, an alternative cost, a kind of
//!   mana) list every variant, so a new one fails to compile until someone
//!   decides how a client answers it.
//! - **Read-only layer sessions.** Queries that ask about many objects open
//!   a layer session on the state they read (crates/core/README.md), never
//!   on a state they then change.
//!
//! # Topics
//!
//! - [`acting`]: [`acting`](acting()), the player the game waits for and who
//!   decides for them, and [`may_send`], whether an action is a person's to
//!   send. A server asks these; `apply` doesn't know who sent an action.
//! - [`casting`]: [`can_cast`], [`cast_info`] (modes, X, kicker, costs,
//!   alternative costs, the Adventure, halves, hand abilities),
//!   [`pending_cast`] (casting as an effect resolves, rule 608.2g).
//! - [`playable`]: [`playable_cards`], every card a player can play now
//!   from any zone, lands and spells, with the action, and their land
//!   plays this turn ([`land_plays`]); [`playable_lands`] for lands alone.
//! - [`elsewhere`]: [`usable_elsewhere`], the cards a player can use now
//!   from outside their hand, each with what lets them ("Flashback"), and
//!   [`offered_elsewhere`], those and the ones they can't use at the moment.
//! - [`why_not`]: [`why_not`](why_not()), why a card or permanent can't be
//!   used now ("Not enough mana", "No legal targets").
//! - [`combat`]: [`attack_options`], what each creature may attack (a
//!   player, a planeswalker, a battle); [`band_options`], which of the
//!   chosen attackers can attack as a band.
//! - [`targets`]: [`target_options`] for a spell, an ability or the pending
//!   decision, and [`first_legal_targets`].
//! - [`costs`]: [`CostChoice`], what a non-mana cost asks for, with
//!   candidates ([`cost_choices`]).
//! - [`mana`]: [`mana_sources`] and [`auto_payment`] (auto-tapping).
//! - [`abilities`]: [`abilities`](abilities()) of an object, for an
//!   "activate" menu.
//! - [`special`]: [`special_actions`], [`unlock_options`],
//!   [`face_up_options`].
//! - [`decisions`]: the pending decision in words
//!   ([`pending_description`], [`pending_description_for`] a viewer),
//!   labels for a pending choice's options ([`choice_labels`]) and the
//!   order to show them in ([`choice_order`]).
//! - [`mana_choice`]: which mana in the pool pays, where that's a choice
//!   ([`mana_choice()`]), and the pool to show ([`mana_view`]).
//! - [`view`]: [`board_view`] (permanents after continuous effects) and
//!   [`card_summary`]; `GameState::view_for` is the hidden-information view.
//! - [`effects`]: [`effects_view`], what a client shows by the players
//!   because no permanent or stack entry shows it (emblems, effects on a
//!   player, delayed triggered abilities).
//! - [`log`]: the last `apply` call's log in words ([`log_text`]) and the
//!   replacement-order choices ([`replacement_choice_text`]).
//! - [`stack`]: [`stack_view`], each spell and ability on the stack with
//!   its card, name, text and targets.
//! - [`describe`]: values in words, for labels.
//! - [`without_words`]: any of these without the words, for a caller that
//!   reads only the rest.
//!
//! The JavaScript bindings (`wasm/`) are a JSON layer over these and
//! `apply`: a client question is answered here, never in the bindings.

pub mod abilities;
pub mod acting;
pub mod casting;
pub mod combat;
pub mod costs;
pub(crate) mod decision_words;
pub mod decisions;
pub mod describe;
pub mod effects;
pub mod elsewhere;
pub mod log;
pub mod mana;
pub mod mana_choice;
pub mod playable;
pub(crate) mod printed;
pub mod reach;
pub mod request;
pub mod special;
pub mod stack;
pub mod targets;
pub mod view;
pub mod why_not;

pub use crate::i18n::without_words;
pub use crate::state::DecisionDescription;
pub use abilities::{
    AbilityInfo, AbilityKind, AbilityModeInfo, ManaOptionsPaidWith, abilities, abilities_for,
    activation_action, can_activate, may_have_abilities_for,
};
pub use acting::{Acting, acting, may_send};
pub use casting::{
    ALTERNATIVE_COSTS, AdventureInfo, CastInfo, EntwineInfo, FaceInfo, FusedInfo, HalfInfo,
    HandAbility, InsetKind, KeywordCostOption, ModesToChoose, OptionalCostInfo, PendingCast,
    PermissionInfo, PrototypeInfo, SpliceOption, bestow_action, can_cast, can_cast_as_adventure,
    can_cast_from_outside, can_cast_prototyped, cast_action, cast_action_from_outside, cast_info,
    cast_info_alone, cast_info_from_outside, cleave_action, converted_action, disturb_action,
    fused_action, modes_to_choose, mutate_action, overload_action, pending_cast,
};
pub(crate) use casting::{casts, only_a_land};
pub use combat::{
    AttackOption, BandOptions, BlockOption, EnlistLabels, ExertLabels, attack_options,
    band_options, block_options, declaration_costs,
};
pub use costs::{CostChoice, CostChoiceKind, cost_choices, cost_choices_with_x};
pub use decisions::{choice_labels, choice_order, pending_description, pending_description_for};
pub use effects::{EffectView, EffectViewKind, effects_view};
pub use elsewhere::{OfferedElsewhere, UsableElsewhere, offered_elsewhere, usable_elsewhere};
pub use log::{ReplacementChoiceText, log_text, replacement_choice_text};
pub use mana::{
    CastingCost, LifePayable, ManaNeeded, ManaSourceOption, ManaTaken, ManaWay, TriggeredManaAsk,
    auto_payment, life_payable, life_payable_symbols, mana_sources, mana_taken, paying_life_for,
    total_cost, triggered_mana_asked, with_triggered_mana,
};
pub use mana_choice::{ManaChoice, ManaView, mana_choice, mana_view};
pub use playable::{
    LandPermission, LandPermissions, LandPlays, PlayKind, PlayableCard, PlayableCards, candidates,
    land_plays, playable_cards, playable_lands,
};
pub use printed::created_ability_text;
pub use reach::{Least, Reach};
pub use request::{Asked, DivisionAnswer, Limit, Request, Shown, asked, request, request_for};
pub use special::{
    CompanionOption, FaceUpKind, FaceUpOption, SpecialActionInfo, SuspendOption, UnlockOption,
    companion_option, face_up_options, special_actions, suspend_options, unlock_options,
};
pub use stack::{StackItemKind, StackItemView, StackTargetView, stack_view};
pub use targets::{TargetOptions, TargetQuery, first_legal_targets, target_options};
pub use view::{
    CardCountersView, CardSummary, CounterView, DungeonView, NextPhase, PermanentView, PhaseKind,
    PhaseView, PhaseWhen, PlayerCounterView, PlayerDesignationView, RoomView, StepView, TurnView,
    board_view, board_view_for, card_summary, dungeon_view, turn_view, turn_view_for,
};
pub use why_not::why_not;

use crate::ability::{Ability, ActivatedAbility};
use crate::card::SplitHalf;
use crate::ids::ObjectId;
use crate::state::GameState;
use std::sync::Arc;

/// Rule 400.11b: `state` with the card `player` owns outside the game at
/// `index` of their sideboard brought in to be played (`Zone::Outside`, as
/// `apply` does with a `CastSpell` or `PlayLand` naming it), and its
/// object, for asking what playing it takes; `None` when there's no such
/// card.
pub(crate) fn brought_in(
    state: &GameState,
    player: crate::ids::PlayerId,
    index: usize,
) -> Option<(GameState, ObjectId)> {
    let mut s = state.clone();
    let id = crate::engine::zones::bring_in_to_play(&mut s, player, index).ok()?;
    Some((s, id))
}

/// `action` (found for a card brought in from outside the game as
/// `object`, `brought_in`) as a client sends it: naming the card by its
/// sideboard `index` (`CardToPlay::Outside`).
pub(crate) fn naming_outside(
    mut action: crate::action::GameAction,
    object: ObjectId,
    index: usize,
) -> crate::action::GameAction {
    if let crate::action::GameAction::CastSpell { card, .. }
    | crate::action::GameAction::PlayLand { card, .. } = &mut action
        && *card == object
    {
        *card = crate::action::CardToPlay::outside(index);
    }
    action
}

/// `state` with `player` playing `card` by the permission of `source` (rule
/// 601.3), for questions about playing it that way.
pub(crate) fn played_by(
    state: &GameState,
    player: crate::ids::PlayerId,
    card: ObjectId,
    source: ObjectId,
) -> GameState {
    GameState {
        playing_by: Some(crate::state::PlayingBy {
            player,
            card,
            source,
        }),
        ..state.clone()
    }
}

/// Rule 601.3: the permissions `player` may choose from to play `card`, by
/// its back face with `back_face` (712.8b, 712.9: that face is judged;
/// `casting::permission_sources`); none when there's at most one, nor when
/// one is named already, nor while an effect that lets cards be played as it
/// resolves waits for an answer (608.2g).
pub(crate) fn permissions_to_name(
    state: &GameState,
    player: crate::ids::PlayerId,
    card: ObjectId,
    back_face: bool,
) -> Vec<ObjectId> {
    if state.playing_by.is_some() || state.pending.is_some() {
        return vec![];
    }
    let turned = back_face.then(|| back_face_up(state, card).ok()).flatten();
    let state = turned.as_ref().unwrap_or(state);
    let sources = crate::engine::casting::permission_sources(state, player, card);
    if sources.len() > 1 { sources } else { vec![] }
}

/// The card a `CastSpell` or `PlayLand` by `player` names: an object's
/// card, or the card of their sideboard it names (rule 400.11b).
pub(crate) fn named_card(
    state: &GameState,
    player: crate::ids::PlayerId,
    card: crate::action::CardToPlay,
) -> Option<&crate::card::CardDefinition> {
    match card {
        crate::action::CardToPlay::Object(id) => state.object(id).map(|o| &*o.card),
        crate::action::CardToPlay::Outside { outside } => {
            state.player(player).sideboard.get(outside)
        }
    }
}

/// Rules 712.8b-c: `state` as casting the back face of the modal
/// double-faced card `id` sees it: with that face up, the only one
/// evaluated. `Err` when `id` has no back face to cast.
pub(crate) fn back_face_up(state: &GameState, id: ObjectId) -> Result<GameState, String> {
    let obj = state.object(id).ok_or_else(|| format!("no object {id}"))?;
    if !obj.card.is_modal_double_faced() || obj.card.is_back_face() {
        return Err(format!("{} has no back face to cast", obj.card.name));
    }
    let turned = obj.card.turned_over().expect("double-faced");
    let mut s = state.clone();
    if let Some(o) = s.objects.get_mut(&id) {
        o.card = Arc::new(turned);
    }
    Ok(s)
}

/// Whether the pending decision is to cast `id` transformed (rule 712.8a;
/// `EffectChoice::CastIfAble::transformed`, a Siege's defeat) or face down
/// (708.4; `EffectChoice::CastIfAble::face_down`).
pub(crate) fn pending_turned_cast(state: &GameState, id: ObjectId) -> bool {
    crate::mechanics::face_down::pending_face_down_cast(state, id)
        || matches!(
            &state.pending,
            Some(crate::state::Decision::EffectChoice {
                choice: crate::state::EffectChoice::CastIfAble {
                    card,
                    or,
                    transformed: true,
                    ..
                },
                ..
            }) if *card == id || or.contains(&id)
        )
}

/// Rules 702.148b / 702.96c: `state` as casting `id` for its cleave or
/// overload cost (`alternative`) sees it: with its changed text. `None`
/// when it has no such cost.
pub(crate) fn text_changed_up(
    state: &GameState,
    id: ObjectId,
    alternative: crate::action::AlternativeCost,
) -> Option<GameState> {
    let mut s = state.clone();
    let payment = crate::action::Payment {
        alternative: Some(alternative),
        ..crate::action::Payment::default()
    };
    crate::mechanics::cleave::begin_casting(&mut s, id, &payment).ok()?;
    Some(s)
}

/// Rule 702.103d: `state` as casting `id` bestowed sees it: a bestowed
/// Aura spell. `None` when it has no bestow.
pub(crate) fn bestowed_up(state: &GameState, id: ObjectId) -> Option<GameState> {
    let mut s = state.clone();
    // Its bestow as it's cast (610.5: granted too), as casting it reads it.
    let owner = s.object(id)?.owner;
    crate::mechanics::bestow::cost(&s.abilities_as_cast(id, owner)).ok()?;
    let o = s.object_mut(id)?;
    o.bestowed = true;
    o.card = std::sync::Arc::new(crate::mechanics::bestow::bestowed(&o.card));
    Some(s)
}

/// Rule 702.140a: `state` as casting `id` for its mutate cost sees it: a
/// mutating creature spell. `None` when it has no mutate.
pub(crate) fn mutating(state: &GameState, id: ObjectId) -> Option<GameState> {
    let mut s = state.clone();
    let owner = s.object(id)?.owner;
    crate::mechanics::mutate::cost(&s.abilities_as_cast(id, owner)).ok()?;
    s.object_mut(id)?.mutating = true;
    Some(s)
}

/// Rules 712.8a / 712.6b: `state` as casting the transforming
/// double-faced card `id` transformed sees it: back face up. `None` when
/// it can't be cast transformed. Rule 708.4: or face down, if that's how
/// the pending decision has it cast.
pub(crate) fn transformed_up(state: &GameState, id: ObjectId) -> Option<GameState> {
    let mut s = state.clone();
    if crate::mechanics::face_down::pending_face_down_cast(state, id) {
        let payment = crate::action::Payment::default();
        crate::mechanics::face_down::begin_casting(&mut s, id, &payment).ok()?;
        return Some(s);
    }
    crate::mechanics::double_faced::cast_transformed(&mut s, id).ok()?;
    Some(s)
}

/// `state` with the split card `id` showing only `half`'s characteristics,
/// as it has them while it's cast as that half (rules 709.3a-b), for asking
/// what casting it that way takes; `None` if it isn't a split card.
pub(crate) fn as_half(state: &GameState, id: ObjectId, half: SplitHalf) -> Option<GameState> {
    let obj = state.object(id)?;
    obj.card.split.as_ref()?;
    let mut spell = obj.card.with_halves(&[half]);
    if let Some(split) = spell.split.as_deref_mut() {
        split.cast = Some(half);
    }
    let mut probe = state.clone();
    let o = probe.object_mut(id)?;
    o.original_card = Some(o.card.clone());
    o.card = spell.into();
    Some(probe)
}

/// `state` with `id` showing a fused split spell's characteristics, as it
/// has them while it's cast fused (rules 702.102a-b), for asking what
/// casting it that way takes; `None` if it can't be cast fused from where
/// it is (no fuse, not in its owner's hand).
pub(crate) fn as_fused(state: &GameState, id: ObjectId) -> Option<GameState> {
    let obj = state.object(id)?;
    let own = obj.card.clone();
    let spell = crate::mechanics::fuse::begin_casting(state, id, &own).ok()?;
    let mut probe = state.clone();
    let o = probe.object_mut(id)?;
    o.original_card = Some(own);
    o.card = spell.into();
    Some(probe)
}

/// `state` with `id` showing its Adventure's or Omen's characteristics, as
/// it has them while it's cast as one (rules 716.3a-b, 721.3a-b), for
/// asking what casting it that way takes; `None` if it has neither.
pub(crate) fn as_adventure(state: &GameState, id: ObjectId) -> Option<GameState> {
    let obj = state.object(id)?;
    let mut adventure = obj.card.inset_spell.as_deref()?.clone();
    adventure.printing = obj.card.printing.clone();
    let mut probe = state.clone();
    let o = probe.object_mut(id)?;
    o.original_card = Some(o.card.clone());
    o.card = adventure.into();
    Some(probe)
}

/// `ability` of `id` as the engine activates it: itself if it's an
/// activated ability, else a keyword's activated form (equip 702.6a,
/// cycling 702.29a, station 702.184a, embalm 702.128a, ninjutsu 702.49a;
/// `mechanics::activated_form`); `None` for one that isn't activated.
pub(crate) fn activated_form_of(
    state: &GameState,
    id: ObjectId,
    ability: Option<&Ability>,
) -> Option<ActivatedAbility> {
    let mut form = match ability? {
        Ability::Activated(a) => a.clone(),
        other => state
            .characteristics_arc(id)
            .and_then(|card| crate::mechanics::activated_form(other, &card))?,
    };
    // Rule 201.5a: what its costs call by the name of the object that
    // granted it is that object.
    if let Some(granter) = form.granted_by {
        for cost in &mut form.costs {
            cost.name_granter(granter);
        }
    }
    Some(form)
}

/// The `k`-element subsets of `0..n`, in lexicographic order.
pub(crate) fn combinations(n: usize, k: usize) -> Vec<Vec<usize>> {
    each_combination(n, k).collect()
}

/// [`combinations`], one at a time.
pub(crate) fn each_combination(n: usize, k: usize) -> impl Iterator<Item = Vec<usize>> {
    let mut next = (k <= n).then(|| (0..k).collect::<Vec<usize>>());
    std::iter::from_fn(move || {
        let combo = next.take()?;
        next = (0..k).rev().find(|&i| combo[i] != i + n - k).map(|i| {
            let first = combo[i] + 1;
            let moved = (0..k - i).map(|later| first + later);
            combo[..i].iter().copied().chain(moved).collect()
        });
        Some(combo)
    })
}

/// An object as a label names it: its card's name, for a face-down one nothing that tells what it is (rule
/// 708.5, as `GameObject::display_name`), or its id when it's
/// gone without a trace.
pub(crate) fn object_name(state: &GameState, id: ObjectId) -> crate::i18n::Arg {
    use crate::i18n::{Arg, tr};
    use crate::zone::Zone;
    let Some(o) = state
        .object(id)
        .or_else(|| state.last_known.get(&id).map(|o| &**o))
    else {
        return Arg::Text(id.to_string());
    };
    match (o.face_down, &o.face_down_as, o.zone) {
        (true, Some(_), Zone::Stack) => Arg::Text(tr!("object-face-down-spell")),
        (true, Some(k), _) if k.is_land() => Arg::Text(tr!("object-face-down-land")),
        (true, Some(_), _) => Arg::Text(tr!("object-face-down-creature")),
        (true, None, _) => Arg::Text(tr!("object-face-down-card")),
        _ => Arg::name(o.card.name.clone()),
    }
}

/// A card part's name and mana cost, as a choice shows it ("Name {1}{W}"),
/// or its name alone when it has no mana cost.
pub(crate) fn name_and_cost(name: &str, cost: &str) -> String {
    use crate::i18n::{Arg, tr};
    if cost.is_empty() {
        crate::i18n::card_name(name)
    } else {
        tr!("cast-name-and-cost", name = Arg::name(name), cost = cost)
    }
}
