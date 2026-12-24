use crate::helpers::*;
use crate::ids::PILLAR_TOMBS_OF_AKU;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Pillar Tombs of Aku: At the beginning of each player's upkeep, that player may sacrifice a creature of their choice. If that player doesn't, they lose 5 life and you sacrifice this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PILLAR_TOMBS_OF_AKU, "Pillar Tombs of Aku", "{2}{B}{B}")
        .with_supertype(Supertype::World)
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::Upkeep, Who::Any),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::ActivePlayer,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::seq(vec![
                        lose(5, PlayerRef::ActivePlayer),
                        Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
                    ]))),
                },
            )
            .with_text("At the beginning of each player's upkeep, that player may sacrifice a creature of their choice. If that player doesn't, they lose 5 life and you sacrifice this enchantment."),
        )
}
