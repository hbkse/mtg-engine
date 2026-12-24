use crate::ids::SANGROPHAGE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaCost;

// Sangrophage: At the beginning of your upkeep, tap this creature unless you pay 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SANGROPHAGE, "Sangrophage", "{B}{B}", &["Zombie"], 3, 3).with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: ManaCost::default(),
                    life: 2,
                },
                then: None,
                otherwise: Some(Box::new(Effect::Tap(Objects::This))),
            },
        )
        .with_text("At the beginning of your upkeep, tap this creature unless you pay 2 life."),
    )
}
