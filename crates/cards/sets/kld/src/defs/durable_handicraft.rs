use crate::helpers::*;
use crate::ids::DURABLE_HANDICRAFT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Durable Handicraft: Whenever a creature you control enters, you may pay {1}. If you do, put a +1/+1 counter on that creature.
// {5}{G}, Sacrifice this enchantment: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DURABLE_HANDICRAFT, "Durable Handicraft", "{1}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(plus_one_counter(Objects::Triggering))),
                    otherwise: None,
                },
            )
            .with_text("Whenever a creature you control enters, you may pay {1}. If you do, put a +1/+1 counter on that creature."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{5}{G}"), Cost::SacrificeThis],
                vec![],
                plus_one_counter_on(Objects::Matching(creatures_you_control())),
            )
            .with_text("{5}{G}, Sacrifice this enchantment: Put a +1/+1 counter on each creature you control."),
        )
}
