use crate::helpers::*;
use crate::ids::OREPLATE_PANGOLIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Oreplate Pangolin: Whenever another artifact you control enters, you may pay {1}. If you do, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OREPLATE_PANGOLIN,
        "Oreplate Pangolin",
        "{1}{R}",
        &["Robot", "Pangolin"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}"),
                    life: 0,
                },
                then: Some(Box::new(plus_one_counter_on(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever another artifact you control enters, you may pay {1}. If you do, put a +1/+1 counter on this creature."),
    )
}
