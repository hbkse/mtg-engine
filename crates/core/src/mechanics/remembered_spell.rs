//! A spell exiled so that its card can later be put back onto the stack as a
//! copy of it (rules 707.10, 400.7).
//!
//! - `Effect::ExileRememberingSpell` ([`exile`]) exiles the spell, and the
//!   card in exile keeps the spell as it was: its copiable values and every
//!   choice made for it ([`RememberedSpell`]).
//! - `Effect::PutOnStackAsRememberedSpell` ([`put_on_stack`]) moves the card
//!   to the stack as that spell again. It isn't cast (nothing that triggers
//!   on a cast spell sees it), no mana was spent on it, and it isn't a copy
//!   without a card: it leaves the stack as its card (400.7), or becomes the
//!   permanent the spell would have (608.3).

use crate::ids::{ObjectId, PlayerId};
use crate::object::GameObject;
use crate::stack::{StackEntry, StackSource};
use crate::state::GameState;
use crate::zone::Zone;
use serde::{Deserialize, Serialize};

/// The spell a card in exile was, for `Effect::PutOnStackAsRememberedSpell`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, schemars::JsonSchema)]
pub struct RememberedSpell {
    pub spell: GameObject,
    pub entry: StackEntry,
}

/// Exiles the spells among `spells` and returns their cards in exile, each
/// remembering the spell it was. A copy of a spell has no card: it ceases to
/// exist (rule 707.10a, 704.5e).
pub(crate) fn exile(s: &mut GameState, spells: Vec<ObjectId>) -> Vec<ObjectId> {
    let mut exiled = vec![];
    for id in spells {
        let Some(spell) = s.object(id).filter(|o| o.zone == Zone::Stack).cloned() else {
            continue;
        };
        let Some(entry) = s.take_spell_entry(id) else {
            continue;
        };
        let Some(card) = crate::engine::zones::move_object(s, id, Zone::Exile) else {
            continue;
        };
        if let Some(o) = s.object_mut(card)
            && o.zone == Zone::Exile
            && !spell.is_copy
        {
            o.remembered_spell = Some(Box::new(RememberedSpell { spell, entry }));
            exiled.push(card);
        }
    }
    exiled
}

/// `player` puts `card`, a card in exile, onto the stack as a copy of the
/// spell it remembers; returns the spell.
pub(crate) fn put_on_stack(
    s: &mut GameState,
    player: PlayerId,
    card: ObjectId,
) -> Option<ObjectId> {
    let RememberedSpell { spell, entry } = *s
        .object(card)
        .filter(|o| o.zone == Zone::Exile)?
        .remembered_spell
        .clone()?;
    let id = crate::engine::zones::move_object(s, card, Zone::Stack)?;
    let o = s.object_mut(id)?;
    // Rule 707.10: the copiable values and the choices made for the spell,
    // its additional and alternative costs included; not what happened to it
    // as an object.
    let mut copy = GameObject {
        id: o.id,
        zone: o.zone,
        timestamp: o.timestamp,
        previous_id: o.previous_id,
        zone_entered_turn: o.zone_entered_turn,
        controller: player,
        base_controller: None,
        counters: Default::default(),
        counter_timestamps: Default::default(),
        // Rule 707.10: a copy isn't cast, and no mana was spent on it.
        cast: false,
        cast_from_hand: false,
        cast_from_graveyard: false,
        cast_from_zone: None,
        cast_by_its_permission: false,
        cast_by: None,
        mana_spent_to_cast: vec![],
        mana_spent_snow: vec![],
        mana_spent_on_x: vec![],
        mana_spent_sources: vec![],
        helped_by: None,
        is_remembered_spell: true,
        ..spell
    };
    // Rules 707.2 / 708.2: a copy of a face-down spell has its face-down
    // characteristics as copiable values and is face up.
    if let Some(kind) = copy.face_down_as.take() {
        copy.face_down = false;
        copy.original_card.get_or_insert_with(|| copy.card.clone());
        copy.card = crate::mechanics::face_down::characteristics_arc(kind);
    }
    *o = copy;
    let targets = entry.targets.clone();
    s.stack.push(StackEntry {
        controller: player,
        source: StackSource::Spell(id),
        mana_spent: vec![],
        mana_spent_sources: vec![],
        ..entry
    });
    s.log(crate::i18n::msg!(
        "log-put-on-stack-as-copy",
        player = s.player_arg(player),
        card = s.name_arg(id)
    ));
    // Rule 115.1: its targets become the targets of a spell again.
    crate::engine::triggers::fire_became_targets(s, &targets, id, player, false, &[]);
    Some(id)
}
