//! Splice (rule 702.47): "Splice onto [quality] [cost]" means "You may
//! reveal this card from your hand as you cast a [quality] spell. If you
//! do, that spell gains the text of this card's rules text and you pay
//! [cost] as an additional cost to cast that spell" (702.47a).
//!
//! - The keyword is `Ability::Splice`, on the card in hand.
//! - The payment names the cards, in the order their effects will happen
//!   (`AdditionalCost::Splice`, 702.47b: each once, all at once, the main
//!   spell's own effects first). [`begin_casting`] checks and reveals them
//!   as the spell is proposed (601.2b) and gives the spell their text, a
//!   text-changing effect (702.47c, 612.10): the card has, from then on,
//!   an `Ability::Spliced` for each, with the splice cost that came with it.
//!   As with cleave, the card keeps that text on the stack and nowhere else
//!   ([`keeps_characteristics`], 702.47e), and a copy of the spell copies it
//!   (707.10).
//! - The costs: added to the total cost like a kicker's ([`add_costs`],
//!   601.2f), the objects their other parts need named in the payment after
//!   those of the spell's own costs, in the same order.
//! - The targets: each card's are announced after the spell's own
//!   ([`with_spliced_targets`], 702.47d), and its instructions are followed
//!   seeing only those ([`instructions`], `Effect::TargetWindow`). "This
//!   spell" in them is the spell on the stack (702.47c).

use crate::ability::{Ability, Cost, SpellAbility};
use crate::action::{AdditionalCost, Payment};
use crate::card::CardDefinition;
use crate::effect::Effect;
use crate::engine::asker::Asker;
use crate::error::InvalidAction;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mana::ManaCost;
use crate::object::GameObject;
use crate::state::GameState;
use crate::target::{ObjectFilter, TargetSpec};
use crate::zone::Zone;
use std::sync::Arc;

impl Ability {
    /// "Splice onto Arcane [mana cost]" (rule 702.47a).
    pub fn splice_onto_arcane(cost: &str) -> Ability {
        Ability::splice_onto_arcane_with(vec![Cost::Mana(
            ManaCost::parse(cost).expect("bad splice cost"),
        )])
    }

    /// "Splice onto Arcane—[costs]" ("Splice onto Arcane—Sacrifice two
    /// Mountains").
    pub fn splice_onto_arcane_with(costs: Vec<Cost>) -> Ability {
        Ability::splice_onto(ObjectFilter::spell().subtype("Arcane"), costs)
    }

    /// "Splice onto [quality] [costs]" (rule 702.47a): `onto` is the spell
    /// ("splice onto instant or sorcery").
    pub fn splice_onto(onto: ObjectFilter, costs: Vec<Cost>) -> Ability {
        Ability::Splice { onto, costs }
    }
}

/// The cards the payment splices onto the spell, in order.
fn named(payment: &Payment) -> Vec<ObjectId> {
    payment
        .additional
        .iter()
        .filter_map(|c| match c {
            AdditionalCost::Splice(id) => Some(*id),
            _ => None,
        })
        .collect()
}

/// Rule 702.47a: the splice cost `card`, in `player`'s hand, has for being
/// spliced onto `spell` as they cast it; `None` when it can't be.
fn splice_cost(
    s: &GameState,
    player: PlayerId,
    spell: ObjectId,
    card: ObjectId,
) -> Option<Vec<Cost>> {
    // The card being cast is on the stack by then (601.2a), so it can't be
    // spliced onto itself.
    if card == spell || !s.player(player).hand.contains(&card) {
        return None;
    }
    s.characteristics_arc(card)?
        .abilities
        .iter()
        .find_map(|a| match a {
            Ability::Splice { onto, costs }
                if crate::engine::targets::matches_ignoring_zone(
                    s,
                    onto,
                    spell,
                    Asker::new(player, Some(card)),
                ) =>
            {
                Some(costs.clone())
            }
            _ => None,
        })
}

/// For clients: the cards in `player`'s hand that can be spliced onto
/// `spell` as they cast it, each with its splice cost.
pub fn candidates(s: &GameState, player: PlayerId, spell: ObjectId) -> Vec<(ObjectId, Vec<Cost>)> {
    s.player(player)
        .hand
        .iter()
        .filter_map(|id| splice_cost(s, player, spell, *id).map(|costs| (*id, costs)))
        .collect()
}

/// Rules 702.47a-c / 601.2b: the cards the payment names are revealed and
/// the spell has their text from now on (an illegal cast is undone with
/// everything else).
pub(crate) fn begin_casting(
    s: &mut GameState,
    player: PlayerId,
    spell: ObjectId,
    payment: &Payment,
) -> Result<(), InvalidAction> {
    let cards = named(payment);
    if cards.is_empty() {
        return Ok(());
    }
    // Rule 702.47b: each card once.
    let twice = cards
        .iter()
        .enumerate()
        .any(|(i, c)| cards[..i].contains(c));
    if twice {
        return Err(InvalidAction::CannotPayCost {
            reason: msg!("errors-splice-once"),
        });
    }
    let mut text = vec![];
    for card in &cards {
        let Some(costs) = splice_cost(s, player, spell, *card) else {
            return Err(InvalidAction::CannotPayCost {
                reason: msg!(
                    "errors-cant-splice",
                    card = crate::error::object_name(s, *card)
                ),
            });
        };
        let Some(from) = s.characteristics_arc(*card) else {
            continue;
        };
        text.push(Ability::Spliced {
            name: from.name.clone(),
            costs,
            text: Box::new(
                from.spell_ability()
                    .cloned()
                    .unwrap_or_else(|| SpellAbility::new(vec![], Effect::Sequence(vec![]))),
            ),
        });
    }
    for card in &cards {
        s.log(msg!(
            "log-splices",
            player = s.player_arg(player),
            card = s.name_arg(*card),
            spell = s.name_arg(spell)
        ));
    }
    // Rule 701.20a: revealed until the spell leaves the stack.
    crate::visibility::show(
        s,
        &cards,
        None,
        crate::visibility::RevealEnds::SpellLeavesStack(spell),
    );
    if let Some(o) = s.object_mut(spell) {
        let own = o.card.clone();
        let mut changed = (*own).clone();
        changed.abilities.extend(text);
        o.card = Arc::new(changed);
        o.original_card.get_or_insert(own);
    }
    Ok(())
}

/// The cards spliced onto a spell with this definition, in order: their
/// names and text.
fn spliced(card: &CardDefinition) -> impl Iterator<Item = (&String, &SpellAbility)> {
    card.abilities.iter().filter_map(|a| match a {
        Ability::Spliced { name, text, .. } => Some((name, &**text)),
        _ => None,
    })
}

/// The names of the cards spliced onto a spell with this definition.
pub(crate) fn spliced_names(card: &CardDefinition) -> Vec<String> {
    spliced(card).map(|(name, _)| name.clone()).collect()
}

/// Rules 702.47a / 601.2f: the splice costs of the cards spliced onto the
/// spell: their mana added to `total`, the rest returned to be paid with
/// the spell's other additional costs (601.2h).
pub(crate) fn add_costs(card: &CardDefinition, total: &mut ManaCost) -> Vec<Cost> {
    let mut rest = vec![];
    for a in card.abilities.iter() {
        let Ability::Spliced { costs, .. } = a else {
            continue;
        };
        for c in costs {
            match c {
                Cost::Mana(m) => total.symbols.extend(m.symbols.iter().cloned()),
                other => rest.push(other.clone()),
            }
        }
    }
    rest
}

/// Rules 702.47d / 601.2c: `own`, what the spell's own text targets, and
/// then what each spliced card's does, each a "target" of its own. A number
/// of targets that varies ("any number of target creatures") is announced
/// last, so when the spell's own does, the spliced cards' targets are
/// announced before its own.
pub(crate) fn with_spliced_targets(card: &CardDefinition, own: Vec<TargetSpec>) -> Vec<TargetSpec> {
    let mut lists: Vec<Vec<TargetSpec>> = spliced(card)
        .map(|(_, text)| text.targets.clone())
        .collect();
    if lists.iter().all(Vec::is_empty) {
        return own;
    }
    let own_last = own.last().is_some_and(|t| t.any_number);
    lists.insert(if own_last { lists.len() } else { 0 }, own);
    let mut specs: Vec<TargetSpec> = vec![];
    for mut list in lists {
        let before = specs.len();
        if before > 0
            && let Some(first) = list.first_mut()
        {
            first.separate_word = true;
        }
        for spec in &mut list {
            spec.shift_target_indices(before);
        }
        specs.extend(list);
    }
    specs
}

/// Where the spell's own targets are among those announced for it (`specs`,
/// from [`with_spliced_targets`]): the first one's place and how many.
pub(crate) fn own_targets(card: &CardDefinition, specs: &[TargetSpec]) -> (usize, usize) {
    let after: usize = spliced(card).map(|(_, text)| text.targets.len()).sum();
    if after == 0 {
        (0, usize::MAX)
    } else if specs.last().is_some_and(|t| t.any_number) {
        (after, usize::MAX)
    } else {
        (0, specs.len().saturating_sub(after))
    }
}

/// Rules 702.47b-c / 608.2c: what the spell does as it resolves: its own
/// instructions, then each spliced card's, each seeing its own targets.
pub(crate) fn instructions(
    card: &CardDefinition,
    specs: &[TargetSpec],
    own: Option<Effect>,
) -> Vec<Effect> {
    let (start, len) = own_targets(card, specs);
    let mut next = if start == 0 { len } else { 0 };
    let mut effects: Vec<Effect> = vec![];
    if spliced(card).next().is_none() {
        effects.extend(own);
        return effects;
    }
    if let Some(own) = own {
        effects.push(Effect::TargetWindow(Some((start, len))));
        effects.push(own);
    }
    for (_, text) in spliced(card) {
        let n = text.targets.len();
        // "That creature" in one card's text isn't one another's moved.
        effects.push(Effect::LastMovedAre(vec![]));
        effects.push(Effect::LastChosenAre(vec![]));
        effects.push(Effect::TargetWindow(Some((next, n))));
        effects.push(text.effect.clone());
        next = next.saturating_add(n);
    }
    effects.push(Effect::TargetWindow(None));
    effects
}

/// Rule 702.47e: a card with spliced text keeps it as it's cast (to the
/// stack), and only there: `old` is the object moving to `to`.
pub(crate) fn keeps_characteristics(old: &GameObject, to: Zone) -> bool {
    to == Zone::Stack && spliced(&old.card).next().is_some()
}
