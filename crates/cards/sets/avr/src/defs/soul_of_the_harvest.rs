use crate::helpers::*;
use crate::ids::SOUL_OF_THE_HARVEST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Soul of the Harvest: Trample
// Whenever another nontoken creature you control enters, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOUL_OF_THE_HARVEST,
        "Soul of the Harvest",
        "{4}{G}{G}",
        &["Elemental"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::enters(creatures_you_control().other().token(false)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever another nontoken creature you control enters, you may draw a card."),
    )
}
