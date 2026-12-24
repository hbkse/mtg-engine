use crate::helpers::*;
use crate::ids::MAXIMIZE_VELOCITY;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::TargetSpec;

// Maximize Velocity: Target creature gets +1/+1 and gains haste until end of turn.
// Jump-start (You may cast this card from your graveyard by discarding a card in addition to paying its other costs. Then exile this card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAXIMIZE_VELOCITY, "Maximize Velocity", "{R}")
        .with_ability(Ability::jump_start())
        .spell(vec![TargetSpec::creature()], pump_and_grant(0, 1, 1, Haste))
}
