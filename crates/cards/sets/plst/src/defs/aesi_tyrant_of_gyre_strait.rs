use crate::helpers::*;
use crate::ids::AESI_TYRANT_OF_GYRE_STRAIT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aesi, Tyrant of Gyre Strait: You may play an additional land on each of your turns.
// Landfall — Whenever a land you control enters, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AESI_TYRANT_OF_GYRE_STRAIT,
        "Aesi, Tyrant of Gyre Strait",
        "{4}{G}{U}",
        &["Serpent"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::AdditionalLand))
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may draw a card."),
    )
}
