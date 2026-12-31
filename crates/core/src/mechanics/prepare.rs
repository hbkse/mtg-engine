//! Preparation cards (rule 723): the prepared designation and the copy of a
//! prepare spell a prepared permanent's controller may cast.
//!
//! Rules implemented here:
//! - 723.3: a prepare spell is never cast from the card itself; its
//!   characteristics define a copy that may be cast.
//! - 723.3a: a permanent becomes prepared only if it has a prepare spell and
//!   isn't prepared already (`become_prepared`).
//! - 723.3b: becoming unprepared removes the designation (`unprepare`).
//! - 723.3c: as it becomes prepared, its controller creates a copy of it in
//!   exile with only its prepare spell's characteristics (those become the
//!   copy's normal characteristics); the copy stays in exile only while the
//!   permanent is on the battlefield and prepared (an exception to 704.5e,
//!   which otherwise removes a copy of a card outside the stack), and the
//!   permanent's controller may cast it (`cast_permission`). Casting it
//!   unprepares the permanent as the spell becomes cast (601.2i,
//!   `unprepare_on_cast`).
//!
//! Extension points: `mechanics::cast_permission` (the copy may be cast
//! from exile), `mechanics::became_cast` (casting it unprepares) and
//! `mechanics::left_battlefield` (the copy ceases to exist when its
//! permanent leaves). "Enters prepared" is a replacement effect modifying
//! how the permanent enters (`zones::apply_enters_replacements`).

use crate::ability::{Ability, StaticAbility};
use crate::card::CardDefinition;
use crate::engine::zones;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::target::ObjectFilter;
use crate::zone::Zone;

impl CardDefinition {
    /// Rules 723.2 / 723.2a: the prepare spell printed in this preparation
    /// card's inset frame (an instant or sorcery built like any other; its
    /// oracle id is the card's, since it's the same card, 723.2c).
    pub fn with_prepare_spell(mut self, mut spell: CardDefinition) -> Self {
        spell.oracle_id = self.oracle_id.clone();
        spell.is_prepare_spell = true;
        self.prepare_spell = Some(Box::new(spell));
        self
    }
}

impl Ability {
    /// "This creature enters prepared" (rule 723.3a).
    pub fn enters_prepared() -> Ability {
        Ability::Static(StaticAbility::EntersPrepared {
            filter: ObjectFilter::attached_self(),
        })
    }
}

/// Rules 723.3a / 723.3c: `id` becomes prepared, if it's a permanent with a
/// prepare spell that isn't prepared already. Returns whether it did.
pub(crate) fn become_prepared(s: &mut GameState, id: ObjectId) -> bool {
    if !s
        .object(id)
        .is_some_and(|o| o.is_on_battlefield() && o.prepared.is_none())
        || !create_copy(s, id)
    {
        return false;
    }
    s.log(msg!("log-becomes-prepared", card = s.name_arg(id)));
    true
}

/// Rule 723.3c: the controller of the permanent `id`, now prepared, creates a
/// copy of its prepare spell in exile, if it has one.
fn create_copy(s: &mut GameState, id: ObjectId) -> bool {
    let Some(obj) = s.object(id) else {
        return false;
    };
    let controller = obj.controller;
    let printing = obj.card.printing.clone();
    // Rule 723.2b: the prepare spell is part of the copiable values.
    let Some(spell) = s
        .characteristics_arc(id)
        .and_then(|c| c.prepare_spell.clone())
    else {
        return false;
    };
    let mut spell = *spell;
    spell.printing = printing;
    // With only the prepare spell's characteristics.
    let copy = s.new_object(spell, controller, Zone::Exile);
    if let Some(c) = s.object_mut(copy) {
        c.is_copy = true;
    }
    s.exile.push(copy);
    if let Some(o) = s.object_mut(id) {
        o.prepared = Some(copy);
    }
    true
}

/// Rules 702.26b / 723.3c: `id` phased out: if it's prepared, it's no longer
/// on the battlefield, and the copy of its prepare spell ceases to exist.
pub(crate) fn phased_out(s: &mut GameState, id: ObjectId) {
    if let Some(copy) = s.object(id).and_then(|o| o.prepared) {
        copy_ceases(s, copy);
    }
}

/// Rule 723.3c: `id` phased in; if it's prepared (702.26d), its controller
/// creates another copy of the prepare spell it has now.
pub(crate) fn phased_in(s: &mut GameState, id: ObjectId) {
    if s.object(id).is_some_and(|o| o.prepared.is_some()) {
        create_copy(s, id);
    }
}

/// Rule 723.3b: `id` becomes unprepared; rule 723.3c: the copy of its
/// prepare spell, if it's still in exile, ceases to exist.
pub(crate) fn unprepare(s: &mut GameState, id: ObjectId) {
    let Some(copy) = s.object_mut(id).and_then(|o| o.prepared.take()) else {
        return;
    };
    s.log(msg!("log-becomes-unprepared", card = s.name_arg(id)));
    copy_ceases(s, copy);
}

/// Rule 723.3c: the copy in exile remains only while its permanent is on
/// the battlefield and prepared; otherwise it ceases to exist.
fn copy_ceases(s: &mut GameState, copy: ObjectId) {
    if s.object(copy).is_some_and(|o| o.zone == Zone::Exile) {
        zones::remove_object(s, copy);
    }
}

/// Rule 723.3c: `player` may cast `card` if it's the copy of the prepare
/// spell of a prepared permanent they control.
pub(crate) fn cast_permission(
    s: &GameState,
    player: PlayerId,
    card: ObjectId,
) -> Option<CastPermission> {
    let _layers = s.layer_session();
    let castable = s.object(card).is_some_and(|o| o.zone == Zone::Exile)
        && s.permanents()
            .any(|o| o.prepared == Some(card) && o.controller == player);
    castable.then_some(CastPermission::new(false))
}

/// Rule 723.3c: the copy of its prepare spell leaves with the permanent.
pub(crate) fn left_battlefield(s: &mut GameState, old: &GameObject) {
    if let Some(copy) = old.prepared {
        copy_ceases(s, copy);
    }
}

/// Rules 723.3c / 601.2i: the permanent whose copy `card` (now cast as
/// `spell`) was loses the prepared designation as the spell becomes cast.
pub(crate) fn unprepare_on_cast(s: &mut GameState, card: ObjectId) {
    let prepared: Vec<ObjectId> = s
        .permanents()
        .filter(|o| o.prepared == Some(card))
        .map(|o| o.id)
        .collect();
    for id in prepared {
        if let Some(o) = s.object_mut(id) {
            o.prepared = None;
        }
        s.log(msg!("log-becomes-unprepared", card = s.name_arg(id)));
    }
}
