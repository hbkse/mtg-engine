//! Omen cards (rule 721): a card with an Omen, an instant or sorcery
//! printed in an inset frame (spell type Omen, 205.3k), that may be cast
//! instead of the card's normal characteristics and is shuffled back into
//! its owner's library as it resolves.
//!
//! Casting the card as its Omen, and its characteristics on the stack and
//! elsewhere (721.2-721.3c, 721.4, 721.5), are shared with adventurer
//! cards: `mechanics::inset_spell`. Rules implemented here:
//! - 721.2: the Omen, built with `with_omen`.
//! - 721.3d: as an Omen spell resolves, its controller shuffles it into its
//!   owner's library instead of putting it into the graveyard
//!   (`shuffle_on_resolution`, extension point
//!   `mechanics::resolved_spell_destination`). Unlike an Adventure
//!   (716.3d), nothing lets the card be cast afterwards.

use crate::card::CardDefinition;
use crate::engine::zones;
use crate::i18n::msg;
use crate::ids::ObjectId;
use crate::state::GameState;
use crate::zone::Zone;

impl CardDefinition {
    /// Rule 721.2: the Omen printed in this omen card's inset frame (an
    /// instant or sorcery with the Omen subtype, built like any other). Its
    /// oracle id is the card's: it's the same card (721.2c).
    pub fn with_omen(self, spell: CardDefinition) -> Self {
        self.with_inset_spell(spell)
    }
}

/// Rule 721.3d: a spell cast as an Omen (not a copy, which ceases to exist
/// instead, 707.10a) is shuffled into its owner's library as it resolves.
/// Returns whether `spell` was one.
pub(crate) fn shuffle_on_resolution(s: &mut GameState, spell: ObjectId) -> bool {
    let Some(obj) = s.object(spell) else {
        return false;
    };
    if !obj.card.is_omen() || obj.is_copy || obj.zone != Zone::Stack {
        return false;
    }
    let owner = obj.owner;
    s.log(msg!("log-shuffled-into-library", card = s.name_arg(spell)));
    zones::move_object(s, spell, Zone::Library(owner));
    zones::shuffle_library(s, owner);
    true
}
