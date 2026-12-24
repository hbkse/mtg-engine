use crate::ids::AMULET_OF_VIGOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Amulet of Vigor: Whenever a permanent you control enters tapped, untap it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(AMULET_OF_VIGOR, "Amulet of Vigor", "{1}").with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().tapped(true)),
            vec![],
            Effect::Untap(Objects::Triggering),
        )
        .with_text("Whenever a permanent you control enters tapped, untap it."),
    )
}
