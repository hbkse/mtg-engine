use crate::helpers::*;
use crate::ids::HIDDEN_HERBALISTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Hidden Herbalists: Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, add {G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIDDEN_HERBALISTS,
        "Hidden Herbalists",
        "{1}{G}",
        &["Human", "Druid"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            revolt(),
            vec![],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Green, ManaType::Green])),
        )
        .with_text("Revolt — When this creature enters, if a permanent left the battlefield under your control this turn, add {G}{G}."),
    )
}
