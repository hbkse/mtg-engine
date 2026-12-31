use crate::helpers::*;
use crate::ids::LILIANAS_DEVOTEE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Liliana's Devotee: Zombies you control get +1/+0.
// At the beginning of your end step, if a creature died this turn, you may pay {1}{B}. If you do, create a 2/2 black Zombie creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANAS_DEVOTEE,
        "Liliana's Devotee",
        "{2}{B}",
        &["Human", "Warlock"],
        2,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Zombie").you_control(),
        1,
        0,
    ))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{1}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::create_tokens(
                    token("m21", token_ids::ZOMBIE_2_2_BLACK),
                    1,
                ))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, if a creature died this turn, you may pay {1}{B}. If you do, create a 2/2 black Zombie creature token."),
    )
}
