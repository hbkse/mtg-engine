use crate::helpers::*;
use crate::ids::BRINGER_OF_THE_BLUE_DAWN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Bringer of the Blue Dawn: You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
// Trample
// At the beginning of your upkeep, you may draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRINGER_OF_THE_BLUE_DAWN,
        "Bringer of the Blue Dawn",
        "{7}{U}{U}",
        &["Bringer"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(bringer_cost())
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(2)),
            },
        )
        .with_text("At the beginning of your upkeep, you may draw two cards."),
    )
}
