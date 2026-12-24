//! Fuse (rule 702.102): "Fuse" on a split card is a static ability that
//! applies while the card is in a player's hand: cast from there, its
//! caster may cast both halves rather than choose one, a fused split spell
//! (702.102a).
//!
//! How it's built: the keyword is `Keyword::Fuse` (on a half; the card has
//! it from either, 709.4c), the choice `CastSpell.fused` (`.fused()` on
//! the cast builder), checked as the spell is proposed (`begin_casting`,
//! from `room::begin_casting`, 601.2a-b): only a card with fuse, only from
//! its owner's hand. From then on the spell has both halves'
//! characteristics combined (702.102b, 709.4d: `with_halves` of both, so
//! its mana cost — and so its total cost, 702.102c, and its mana value —
//! is both halves'), with one spell ability made of the two (`fused`):
//! the left half's targets and then the right half's, each half a new
//! instance of the word "target" (so one object may be the target of
//! each half), and its instructions the left half's followed by the right
//! half's (702.102d), each seeing only its own targets
//! (`Effect::TargetWindow`). On resolution the targets are checked as for
//! any spell (608.2b): it's countered only if all of them are illegal,
//! and a half whose targets are illegal does nothing with them.
//! `SplitCard::fused` keeps those characteristics on the stack
//! (`room::is_cast_half`), and `room::whole_card` undoes them.

use crate::ability::{Ability, Keyword, SpellAbility};
use crate::card::{CardDefinition, SplitHalf};
use crate::effect::Effect;
use crate::error::InvalidAction;
use crate::i18n::{Arg, msg};
use crate::ids::ObjectId;
use crate::state::GameState;
use crate::zone::Zone;

/// Rules 702.102b / 709.4d: `card` (a split card, both halves) as a fused
/// split spell: both halves' characteristics, and one spell ability doing
/// the left half and then the right half (702.102d). `None` when a half
/// isn't an instant or sorcery with one spell ability.
pub fn fused(card: &CardDefinition) -> Option<CardDefinition> {
    let split = card.split.as_deref()?;
    let left = split.left.spell_ability()?;
    let right = split.right.spell_ability()?;
    if !left.modes.is_empty() || !right.modes.is_empty() {
        return None;
    }
    let mut targets = left.targets.clone();
    let mut right_targets = right.targets.clone();
    if let Some(first) = right_targets.first_mut() {
        // Each half's "target" is its own instance of the word.
        first.separate_word = true;
    }
    for spec in &mut right_targets {
        spec.shift_target_indices(targets.len());
    }
    let left_count = targets.len();
    targets.extend(right_targets);
    let effect = Effect::Sequence(vec![
        Effect::TargetWindow(Some((0, left_count))),
        left.effect.clone(),
        Effect::TargetWindow(Some((left_count, usize::MAX))),
        right.effect.clone(),
        Effect::TargetWindow(None),
    ]);
    let mut spell = SpellAbility::new(vec![], effect);
    spell.targets = targets;
    let mut fused = card.with_halves(&SplitHalf::BOTH);
    let mut abilities: Vec<Ability> = vec![Ability::Spell(spell)];
    abilities.extend(
        fused
            .abilities
            .iter()
            .filter(|a| !matches!(a, Ability::Spell(_)))
            .cloned(),
    );
    fused.abilities = abilities.into();
    if let Some(split) = fused.split.as_deref_mut() {
        split.cast = None;
        split.fused = true;
    }
    Some(fused)
}

/// Rule 702.102a: `card` (an object, its own card `own`) is being cast as a
/// fused split spell: only a split card with fuse, only from its owner's
/// hand. Returns the spell's characteristics.
pub(crate) fn begin_casting(
    s: &GameState,
    card: ObjectId,
    own: &CardDefinition,
) -> Result<CardDefinition, InvalidAction> {
    let obj = s.object(card).ok_or(InvalidAction::NoSuchObject(card))?;
    let bad = || InvalidAction::InvalidChoice {
        reason: msg!("errors-cant-fuse", card = Arg::name(&own.name)),
    };
    if !own.has_printed_keyword(Keyword::Fuse) || obj.zone != Zone::Hand(obj.owner) {
        return Err(bad());
    }
    fused(own).ok_or_else(bad)
}
