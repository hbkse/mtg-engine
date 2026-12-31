//! Decisions: the pending decision in words ([`pending_description`]), and
//! labels for the options of a pending decision whose options are effects
//! or costs rather than objects, players or words the decision lists
//! itself.

use super::describe::{describe_card_option, describe_door_option, describe_option};
use crate::i18n::tr;
use crate::ids::PlayerId;
use crate::state::{Decision, DecisionDescription, EffectChoice, GameState};

/// The pending decision in words, addressed to the player deciding ("you",
/// "your opponent"): its source card, what is decided ("Choose new
/// targets for the copy of Tweeze", "Scry 2"; for a "you may", what may be
/// done) and more about it; `None` when no decision is pending. Written
/// from the whole state: for a client showing one player's view, use
/// [`pending_description_for`].
pub fn pending_description(state: &GameState) -> Option<DecisionDescription> {
    super::decision_words::describe(state)
}

/// [`pending_description`] as `viewer` may see it: still addressed to the
/// player deciding, but for anyone else written from their view of the
/// game (`GameState::view_for`), so it names nothing hidden from them (a
/// card in the decider's hand). No viewer, or the decider, sees it whole.
pub fn pending_description_for(
    state: &GameState,
    viewer: Option<PlayerId>,
) -> Option<DecisionDescription> {
    match (viewer, &state.pending) {
        (Some(v), Some(d)) if d.player() != v => {
            super::decision_words::describe(&state.view_for(v))
        }
        _ => super::decision_words::describe(state),
    }
}

/// Labels for the options of the pending decision, in order: for a decision
/// answered with `ChooseOption`, label `i` is option `i`'s ("trample",
/// "haste" for "your choice of" (rule 608.2d); each cost, then "Don't pay"
/// (118.12a); "red to blue" (612.1); a mode's line of the card's text
/// (700.2); "Pay 2 life" / "Enter tapped"; "Put it into your hand" for
/// discover's card not cast (701.57a); for "one or more colors" (105.3,
/// answered with a bitmask), label `i` is the color of bit `i`); for one
/// answered with `ChooseName` among listed names, the names. Empty when no
/// decision is pending or its options are objects, cards, players, numbers
/// or targets the decision lists itself. A name listed for `ChooseName` is
/// labelled in words: answer with the name the decision lists at the same
/// position. Where only some options have words ("Stop revealing" after the
/// cards), or some aren't offered any more (a mode already chosen), the
/// labels of the others are blank. Built with the
/// decision's own words ([`pending_description`]).
pub fn choice_labels(state: &GameState) -> Vec<String> {
    match &state.pending {
        Some(Decision::EffectChoice { choice, .. })
        | Some(Decision::ReplacementEffectChoice { choice, .. }) => {
            let own = effect_choice_labels(state, choice);
            if own.is_empty() {
                super::decision_words::labels(state)
            } else {
                own
            }
        }
        Some(_) => super::decision_words::labels(state),
        None => vec![],
    }
}

/// The order to show `choice_labels` in: option numbers (indices into the
/// labels), first shown first. The words list the affirmative answer of a
/// yes/no-shaped decision first ("Yes | No", "Skip it | Don't skip it",
/// "Pay 2 life | Enter tapped", each cost then "Don't pay"), though option
/// 1 is the yes and 0 the no in `ChooseOption`. The identity when the
/// labels read in option order; empty when there are no labels. An option
/// the decision refuses now is labelled but left out (rule 105.1: a second
/// color already chosen first), so every option listed is accepted. For a
/// choice of "one or more colors" (a bitmask answer) it orders the colors.
pub fn choice_order(state: &GameState) -> Vec<usize> {
    if let Some((_, choice)) = state.pending.as_ref().and_then(Decision::effect_choice) {
        let own = effect_choice_labels(state, choice);
        if !own.is_empty() {
            return (0..own.len()).collect();
        }
    }
    super::decision_words::order(state)
}

/// `choice_labels` for an effect's choice. Every effect choice is listed
/// (no `_` arm), so a new one fails to compile here until someone decides
/// whether its options need labels.
fn effect_choice_labels(state: &GameState, choice: &EffectChoice) -> Vec<String> {
    use EffectChoice as C;
    match choice {
        // Rule 608.2d: the types to name (answered with `ChooseName`).
        C::CreatureTypeAmong { among, .. } => {
            among.iter().map(|t| crate::i18n::subtype(t)).collect()
        }
        C::ChoiceOf { options } => options
            .iter()
            .map(|o| {
                describe_door_option(state, o)
                    .or_else(|| describe_card_option(state, o))
                    .unwrap_or_else(|| describe_option(o))
            })
            .collect(),
        // Rule 118.12a: one label per cost, then declining.
        C::ChooseCost { options, .. } => options
            .iter()
            .map(|cost| super::printed::cost(state, cost))
            .chain(std::iter::once(tr!("decision-label-dont-pay")))
            .collect(),
        C::NumberAmong { among, .. } => among
            .iter()
            .map(|n| tr!("decision-label-number", number = *n))
            .collect(),
        // Rule 612.1: one label per replacement of a word ("red to blue").
        C::ChangeText { options, .. } => options
            .iter()
            .map(|(from, to)| {
                tr!(
                    "decision-label-change-text",
                    from = from.to_string(),
                    to = to.to_string()
                )
            })
            .collect(),
        // Rule 309.2a: the dungeons by name.
        C::ChooseDungeon { options, .. } => options
            .iter()
            .map(|id| {
                state
                    .card_table
                    .get(id)
                    .map(|c| crate::i18n::card_name(&c.name))
                    .unwrap_or_default()
            })
            .collect(),
        // Rule 309.5a: the rooms by name (309.4b).
        C::ChooseRoom { dungeon, rooms } => rooms
            .iter()
            .map(|r| {
                state
                    .object(*dungeon)
                    .and_then(|o| o.card.rooms.get(*r as usize))
                    .map(|room| crate::i18n::card_text(&room.name))
                    .unwrap_or_default()
            })
            .collect(),
        // Rules 122.6 / 608.2d: one label per kind of counter ("+1/+1",
        // "oil").
        // Rule 701.38a: the words or colors voted for (a player is shown).
        C::Vote { on, .. } => match on {
            crate::mechanics::vote::Ballot::Choices(all) => all.iter().map(|c| c.label()).collect(),
            _ => vec![],
        },
        C::CounterKind {
            options, optional, ..
        } => options
            .iter()
            .map(|k| super::describe::counter_name(k).to_string())
            .chain(optional.then(|| tr!("decision-label-no-counter")))
            .collect(),
        // Options the client shows from the choice itself: objects, cards,
        // players, counters, mana types, numbers, words, piles, a yes/no
        // with its `description`, or a cost given as mana and life.
        C::Discard { .. }
        | C::DiscardToLibrary { .. }
        | C::SacrificeOrDiscard { .. }
        | C::Behold { .. }
        | C::Blight { .. }
        | C::Sacrifice { .. }
        | C::TopOrBottom { .. }
        | C::MutateOver { .. }
        | C::TapAnyNumber { .. }
        | C::CastCopy { .. }
        | C::CastOneOfCopies { .. }
        | C::CastAnyOf { .. }
        | C::CastIfAble { .. }
        | C::Untap { .. }
        | C::NewTargets { .. }
        | C::SeparatePiles { .. }
        | C::ChoosePile { .. }
        | C::GrantPlay { .. }
        | C::ChooseObjects { .. }
        | C::Scry { .. }
        | C::Fateseal { .. }
        | C::Surveil { .. }
        | C::ChooseCards { .. }
        | C::FromOutsideGame { .. }
        | C::RevealFromOutsideGame { .. }
        | C::ChooseRevealedFromOutsideGame { .. }
        | C::SearchWithOutsideGame { .. }
        | C::ChooseFoundCards { .. }
        | C::RemoveCounters { .. }
        | C::AttackTarget { .. }
        | C::Fight { .. }
        | C::DamageRecipient { .. }
        | C::ChangeCreatureType { .. }
        | C::CreatureType
        | C::CardName { .. }
        | C::Color
        | C::CardType
        | C::PermanentType
        | C::CardTypeAmong { .. }
        | C::FriendOrFoe { .. }
        | C::Colors
        | C::Number { .. }
        | C::BidLife { .. }
        | C::ActivateManaAbilities { .. }
        | C::BasicLandType
        | C::LandType
        | C::PlaneswalkerType
        | C::NonbasicLandType
        | C::SecondBasicLandType
        | C::DivideDamage { .. }
        | C::DistributeCounters { .. }
        | C::HybridMana { .. }
        | C::OrderTimestamps { .. }
        | C::OrderCards { .. }
        | C::ArrangeGraveyard { .. }
        | C::LibraryPositions { .. }
        | C::ApplyReplacement { .. }
        | C::AssignItsDamageYourself { .. }
        | C::Optional { .. }
        | C::Proliferate { .. }
        | C::CreatureTypeOtherThan { .. }
        | C::PayCost { .. } => vec![],
    }
}
