use crate::helpers::*;
use crate::ids::RUSTSPORE_RAM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Rustspore Ram: When this creature enters, destroy target Equipment.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUSTSPORE_RAM, "Rustspore Ram", "{4}", &["Sheep"], 1, 3)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(equipment())],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("When this creature enters, destroy target Equipment."),
        )
}
