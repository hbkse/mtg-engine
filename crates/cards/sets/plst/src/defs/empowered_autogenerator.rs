use crate::helpers::{ANY_COLOR, charge_counters, named, put_counters, tap_mana_ability};
use crate::ids::EMPOWERED_AUTOGENERATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};

// Empowered Autogenerator: This artifact enters tapped.
// {T}: Put a charge counter on this artifact. Add X mana of any one color, where X is the number of charge counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EMPOWERED_AUTOGENERATOR, "Empowered Autogenerator", "{4}")
        .with_ability(Ability::enters_tapped())
        // Rule 608.2c: X counts the counter just put on it.
        .with_ability(tap_mana_ability(Effect::seq(vec![
            put_counters(Objects::This, named("charge"), 1),
            Effect::produce(ManaProduce::ChoiceCounted {
                options: ANY_COLOR.to_vec(),
                count: charge_counters(),
            }),
        ]))
        .with_text("{T}: Put a charge counter on this artifact. Add X mana of any one color, where X is the number of charge counters on this artifact."))
}
