use crate::helpers::*;
use crate::ids::MINDFUL_BIOMANCER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mindful Biomancer: When this creature enters, you gain 1 life.
// {2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINDFUL_BIOMANCER,
        "Mindful Biomancer",
        "{1}{G}",
        &["Dryad", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(1))
            .with_text("When this creature enters, you gain 1 life."),
    )
    .with_ability(
        Ability::activated_once_per_turn(vec![mana("{2}{G}")], vec![], Effect::pump_self(2, 2))
            .with_text(
                "{2}{G}: This creature gets +2/+2 until end of turn. Activate only once each turn.",
            ),
    )
}
