use crate::helpers::*;
use crate::ids::SKULL_FRACTURE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Skull Fracture: Target player discards a card.
// Flashback {3}{B} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SKULL_FRACTURE, "Skull Fracture", "{B}")
        .spell(
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_ability(Ability::flashback("{3}{B}"))
}
