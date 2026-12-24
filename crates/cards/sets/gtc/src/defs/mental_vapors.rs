use crate::helpers::*;
use crate::ids::MENTAL_VAPORS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Mental Vapors: Target player discards a card.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MENTAL_VAPORS, "Mental Vapors", "{3}{B}")
        .spell(
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .cipher()
}
