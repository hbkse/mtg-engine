use crate::helpers::*;
use crate::ids::NADIERS_NIGHTBLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Nadier's Nightblade: Whenever a token you control leaves the battlefield, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NADIERS_NIGHTBLADE, "Nadier's Nightblade", "{2}{B}", &["Elf", "Warrior"], 1, 3)
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::permanent().token(true).you_control()),
                vec![],
                drain(1),
            )
            .with_text("Whenever a token you control leaves the battlefield, each opponent loses 1 life and you gain 1 life."),
        )
}
