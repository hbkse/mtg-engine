use crate::helpers::*;
use crate::ids::WIREWOOD_SAVAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wirewood Savage: Whenever a Beast enters, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIREWOOD_SAVAGE, "Wirewood Savage", "{2}{G}", &["Elf"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::enters(of_type("Beast")),
                vec![],
                may(Effect::draw(1)),
            )
            .with_text("Whenever a Beast enters, you may draw a card."),
        )
}
