use crate::ids::URENIS_REBUFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Ureni's Rebuff: Return target creature to its owner's hand.
// Harmonize {5}{U} (You may cast this card from your graveyard for its harmonize cost. You may tap a creature you control to reduce that cost by {X}, where X is its power. Then exile this spell.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(URENIS_REBUFF, "Ureni's Rebuff", "{1}{U}")
        .spell(
            vec![TargetSpec::creature()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_ability(Ability::harmonize("{5}{U}"))
}
