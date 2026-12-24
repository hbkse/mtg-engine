//! Flip cards (rule 710) and the flipped status (rule 110.5).
//!
//! How it's built: a card's definition is its top half, which carries its
//! bottom half in `CardDefinition::flip` (built with `flips_into`); each
//! half carries the other. A game object's `card` is the half whose
//! characteristics it has, so the engine reads it like any card:
//! - 710.1a / 710.2: the top half everywhere but on the battlefield, and
//!   there until the permanent flips; 710.1b: the bottom half's name, text
//!   box, type line, power and toughness while it's flipped; 710.1c: with
//!   the card's own mana cost and color.
//! - 110.5 / 110.5b-c: flipped is a status (`GameObject::flipped`), which a
//!   permanent has whatever its card is: one that isn't a flip card shows
//!   nothing of it until it becomes a copy of one (`GameObject::set_half`,
//!   called wherever a permanent's `card` becomes another).
//! - 710.4: flipping is one way, and ends as the permanent leaves the
//!   battlefield (`zones::move_object`).
//! - 707.2: status isn't copied: a copy of a flipped permanent copies the
//!   whole flip card and is unflipped (`GameObject::copiable_values`). An
//!   exception of the copy effect applies to both halves (707.9b, 110.5c's
//!   example: "Stabwhisker the Odious ... with the Dimir Doppelganger
//!   ability").
//! - "Return it to the battlefield flipped" (110.5b: a spell or ability
//!   says otherwise): `put_onto_battlefield_flipped`.
//! - 710.5 / 201.4c: either half's name may be chosen as a card name.

use crate::card::{CardDefinition, FlipCard};
use crate::engine::zones;
use crate::i18n::{Arg, msg};
use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::state::GameState;
use std::sync::Arc;

impl CardDefinition {
    /// Rule 710.1: a flip card, `self` its top half and `bottom` its bottom
    /// half. Rule 710.1c: the bottom half has the card's mana cost and
    /// color.
    pub fn flips_into(mut self, mut bottom: CardDefinition) -> Self {
        bottom.oracle_id = self.oracle_id.clone();
        bottom.mana_cost = self.mana_cost.clone();
        bottom.colors = self.colors.clone();
        bottom.flip = None;
        self.flip = Some(Box::new(FlipCard {
            flipped: false,
            other_half: bottom,
        }));
        self
    }

    /// Rule 710.1b: this is the bottom half of a flip card.
    pub fn is_bottom_half(&self) -> bool {
        self.flip.as_ref().is_some_and(|f| f.flipped)
    }

    /// Rule 710.1b: the bottom half of a flip card, whichever half this is;
    /// `None` for every other card.
    pub fn bottom_half(&self) -> Option<&CardDefinition> {
        match &self.flip {
            Some(f) if f.flipped => Some(self),
            Some(f) => Some(&f.other_half),
            None => None,
        }
    }

    /// Rule 710.2: the flip card with the characteristics of its other
    /// half; `None` for a card that isn't one.
    pub fn other_half_up(&self) -> Option<CardDefinition> {
        let flip = self.flip.as_ref()?;
        let mut was = self.clone();
        was.flip = None;
        // Which printing it is, and whether it's a token, goes with the
        // half that applies.
        was.printing = None;
        was.is_token = false;
        let mut card = flip.other_half.clone();
        card.printing = self.printing.clone();
        card.is_token = self.is_token;
        card.flip = Some(Box::new(FlipCard {
            flipped: !flip.flipped,
            other_half: was,
        }));
        Some(card)
    }
}

/// Rule 710.2: `card` as a permanent with this flipped status has it (and
/// unflipped, as it is anywhere else and as it's copied).
pub(crate) fn half(card: Arc<CardDefinition>, flipped: bool) -> Arc<CardDefinition> {
    match &card.flip {
        Some(f) if f.flipped != flipped => card.other_half_up().map(Arc::new).unwrap_or(card),
        _ => card,
    }
}

impl GameObject {
    /// Rules 710.2 / 110.5c: gives the object the half of its `card` its
    /// flipped status says, after its `card` or that status changed.
    pub(crate) fn set_half(&mut self) {
        self.card = half(self.card.clone(), self.flipped);
    }
}

/// Rule 710.4: the permanent `id` flips; one that's flipped stays so.
pub(crate) fn flip(s: &mut GameState, id: ObjectId) {
    let Some(obj) = s
        .object_mut(id)
        .filter(|o| o.is_on_battlefield() && !o.flipped)
    else {
        return;
    };
    let from = obj.name_arg();
    obj.flipped = true;
    obj.set_half();
    let to = obj.name_arg();
    s.log(msg!("log-flips", from = from, to = to));
}

/// Rule 110.5b: puts `card` onto the battlefield under `controller`'s
/// control flipped.
pub(crate) fn put_onto_battlefield_flipped(
    s: &mut GameState,
    card: ObjectId,
    controller: PlayerId,
) -> Option<ObjectId> {
    // Flipped as it moves, so what it will be on the battlefield is what's
    // checked as it enters (614.12).
    let was = s.object(card)?.card.clone();
    if let Some(o) = s.object_mut(card) {
        o.flipped = true;
        o.set_half();
    }
    let entered = zones::move_to_battlefield(s, card, controller, false);
    // It stayed where it was: only a permanent has status (110.5d).
    if entered.is_none()
        && let Some(o) = s.object_mut(card)
    {
        o.card = was.clone();
        o.flipped = false;
    }
    if let Some(new) = entered.filter(|_| was.flip.is_some()) {
        s.log(msg!(
            "log-enters-flipped",
            card = Arg::name(was.name.clone()),
            to = s.name_arg(new)
        ));
    }
    entered
}
