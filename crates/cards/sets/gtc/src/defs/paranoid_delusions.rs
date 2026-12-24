use crate::ids::PARANOID_DELUSIONS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Paranoid Delusions: Target player mills three cards.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PARANOID_DELUSIONS, "Paranoid Delusions", "{U}{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .cipher()
}
