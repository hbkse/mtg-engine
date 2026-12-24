//! Adventurer cards (rule 716): a card with an Adventure, an instant or
//! sorcery printed in an inset frame, that may be cast instead of the card's
//! normal characteristics and sends the card on an adventure in exile.
//!
//! Casting the card as its Adventure, and its characteristics on the stack
//! and elsewhere (716.2-716.3c, 716.4, 716.5), are shared with omen cards:
//! `mechanics::inset_spell`. Rules implemented here:
//! - 716.2: the Adventure, built with `with_adventure`.
//! - 716.3d: as it resolves, its controller exiles it instead of putting it
//!   into the graveyard (`exile_on_resolution`), and may play the card for
//!   as long as it remains exiled (`GameObject::on_adventure`,
//!   `cast_permission`) but not cast it as an Adventure that way; other
//!   permissions may still let it be cast as an Adventure.
//!
//! Extension points: `mechanics::cast_permission` (the card may be cast from
//! exile), `mechanics::land_play_permission` (a land card on an adventure
//! may be played from exile, 716.3d / 305.1) and `mechanics::resolved_spell_destination` (where an Adventure
//! goes as it resolves).

use crate::card::CardDefinition;
use crate::engine::zones;
use crate::i18n::msg;
use crate::ids::{ObjectId, PlayerId};
use crate::mechanics::CastPermission;
use crate::object::GameObject;
use crate::state::GameState;
use crate::zone::Zone;

impl CardDefinition {
    /// Rule 716.2: the Adventure printed in this adventurer card's inset
    /// frame (an instant or sorcery with the Adventure subtype, built like
    /// any other). Its oracle id is the card's: it's the same card (716.2c).
    pub fn with_adventure(self, spell: CardDefinition) -> Self {
        self.with_inset_spell(spell)
    }
}

/// Rule 716.3d: a spell cast as an Adventure (not a copy, which ceases to
/// exist instead, 707.10a) is exiled by its controller as it resolves, and
/// that player may play the card while it remains exiled. Returns whether
/// `spell` was one.
pub(crate) fn exile_on_resolution(s: &mut GameState, spell: ObjectId) -> bool {
    let Some(obj) = s.object(spell) else {
        return false;
    };
    if !obj.card.is_adventure() || obj.is_copy || obj.zone != Zone::Stack {
        return false;
    }
    let controller = obj.controller;
    s.log(msg!("log-adventure", card = s.name_arg(spell)));
    if let Some(exiled) = zones::move_object(s, spell, Zone::Exile)
        && let Some(o) = s.object_mut(exiled)
        && o.zone == Zone::Exile
    {
        o.on_adventure = Some(controller);
    }
    true
}

/// Rule 716.3d: `player` may cast `card` from exile if it went on an
/// adventure for them, but not as an Adventure (a card being cast as one
/// already has the Adventure's characteristics, `inset_spell::begin_casting`).
pub(crate) fn cast_permission(player: PlayerId, card: &GameObject) -> Option<CastPermission> {
    (card.zone == Zone::Exile && card.on_adventure == Some(player) && !card.card.is_inset_spell)
        .then_some(CastPermission::new(false))
}

/// Rules 716.3d / 305.1: an adventurer card that is a land (a Town with an
/// Adventure) may be played from exile by the player it went on an
/// adventure for; playing it is still that turn's land play (305.2).
pub(crate) fn land_play_permission(player: PlayerId, card: &GameObject) -> bool {
    card.zone == Zone::Exile && card.on_adventure == Some(player) && !card.card.is_inset_spell
}
