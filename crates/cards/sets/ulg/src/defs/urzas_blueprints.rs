use crate::ids::URZAS_BLUEPRINTS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Urza's Blueprints: Echo {6} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// {T}: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(URZAS_BLUEPRINTS, "Urza's Blueprints", "{6}")
        .with_ability(Ability::echo("{6}"))
        .with_ability(
            Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1))
                .with_text("{T}: Draw a card."),
        )
}
