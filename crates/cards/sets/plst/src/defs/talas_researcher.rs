use crate::helpers::*;
use crate::ids::TALAS_RESEARCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Talas Researcher: {T}: Draw a card. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TALAS_RESEARCHER,
        "Talas Researcher",
        "{4}{U}",
        &["Human", "Pirate", "Wizard"],
        1,
        1,
    )
    .with_ability(
        before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![], Effect::draw(1)))
            .with_text(
                "{T}: Draw a card. Activate only during your turn, before attackers are declared.",
            ),
    )
}
