use crate::helpers::*;
use crate::ids::GRAZING_GLADEHART;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Grazing Gladehart: Landfall — Whenever a land you control enters, you may gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAZING_GLADEHART,
        "Grazing Gladehart",
        "{2}{G}",
        &["Antelope"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::gain_life(2)),
            },
        )
        .with_text("Landfall — Whenever a land you control enters, you may gain 2 life."),
    )
}
