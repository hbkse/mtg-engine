use crate::ids::SCARSCALE_RITUAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Scarscale Ritual: As an additional cost to cast this spell, put a -1/-1 counter on a creature you control.
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCARSCALE_RITUAL, "Scarscale Ritual", "{1}{U/B}")
        .with_ability(Ability::AdditionalCost(Cost::Blight(1)))
        .spell(vec![], Effect::draw(2))
}
