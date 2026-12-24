use crate::helpers::*;
use crate::ids::MIDNIGHT_RECOVERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Midnight Recovery: Return target creature card from your graveyard to your hand.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MIDNIGHT_RECOVERY, "Midnight Recovery", "{3}{B}")
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .cipher()
}
