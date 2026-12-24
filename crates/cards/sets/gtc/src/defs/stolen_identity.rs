use crate::helpers::*;
use crate::ids::STOLEN_IDENTITY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stolen Identity: Create a token that's a copy of target artifact or creature.
// Cipher (Then you may exile this spell card encoded on a creature you control. Whenever that creature deals combat damage to a player, its controller may cast a copy of the encoded card without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STOLEN_IDENTITY, "Stolen Identity", "{4}{U}{U}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]),
            )],
            token_copy(Objects::Target(0), Default::default()),
        )
        .cipher()
}
