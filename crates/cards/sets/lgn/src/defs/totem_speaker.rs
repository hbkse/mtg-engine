use crate::helpers::*;
use crate::ids::TOTEM_SPEAKER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Totem Speaker: Whenever a Beast enters, you may gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOTEM_SPEAKER,
        "Totem Speaker",
        "{4}{G}",
        &["Elf", "Druid"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(of_type("Beast")),
            vec![],
            may(Effect::gain_life(3)),
        )
        .with_text("Whenever a Beast enters, you may gain 3 life."),
    )
}
