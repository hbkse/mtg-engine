use crate::helpers::*;
use crate::ids::ABSTRACT_PAINTMAGE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::turn::Step;

// Abstract Paintmage: At the beginning of your first main phase, add {U}{R}. Spend this mana only to cast instant and sorcery spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ABSTRACT_PAINTMAGE, "Abstract Paintmage", "{U}{U/R}{R}", &["Djinn", "Sorcerer"], 2, 2)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::PrecombatMain, Who::You),
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Fixed(vec![Blue, Red]),
                    restriction: Some(instant_and_sorcery_mana()),
                    rider: None,
                    persistent: false,
                },
            )
            .with_text("At the beginning of your first main phase, add {U}{R}. Spend this mana only to cast instant and sorcery spells."),
        )
}
