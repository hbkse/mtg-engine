use crate::helpers::*;
use crate::ids::SACRED_MESA;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Sacred Mesa: At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a Pegasus.
// {1}{W}: Create a 1/1 white Pegasus creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SACRED_MESA, "Sacred Mesa", "{2}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent().subtype("Pegasus").you_control(),
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(
                        mtg_engine_core::effect::Objects::Matching(ObjectFilter::attached_self()),
                    ))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a Pegasus."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}{W}")],
                vec![],
                Effect::create_tokens(token("tsb", token_ids::PEGASUS_1_1_WHITE), 1),
            )
            .with_text("{1}{W}: Create a 1/1 white Pegasus creature token with flying."),
        )
}
