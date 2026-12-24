use crate::ids::TARPAN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tarpan: When this creature dies, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TARPAN, "Tarpan", "{G}", &["Horse"], 1, 1).with_ability(
        Ability::when_dies(Effect::gain_life(1))
            .with_text("When this creature dies, you gain 1 life."),
    )
}
