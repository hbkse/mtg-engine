use crate::helpers::*;
use crate::ids::ICHOR_ELIXIR;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Ichor Elixir: If you would roll one or more planar dice, instead roll that many planar dice plus one and ignore one.
// {T}: Add {C}{C}.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ICHOR_ELIXIR, "Ichor Elixir", "{4}")
        // Its first ability changes rolls of the planar die (rule 901.3),
        // which no game without the planar deck makes: it never does
        // anything in the games played here, and isn't written.
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![
                ManaType::Colorless,
                ManaType::Colorless,
            ])),
        ))
}
