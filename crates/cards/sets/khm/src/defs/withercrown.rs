use crate::helpers::*;
use crate::ids::WITHERCROWN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Withercrown: Enchant creature
// Enchanted creature has base power 0 and has "At the beginning of your upkeep, you lose 1 life unless you sacrifice this creature."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WITHERCROWN,
        "Withercrown",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(becomes(CharacteristicChanges {
        set_base_power: Some(0),
        ..Default::default()
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::You),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::attached_self(),
                    },
                    then: None,
                    otherwise: Some(Box::new(lose(1, PlayerRef::Controller))),
                },
            )
            .with_text("At the beginning of your upkeep, you lose 1 life unless you sacrifice this creature."),
        ),
    }))
}
