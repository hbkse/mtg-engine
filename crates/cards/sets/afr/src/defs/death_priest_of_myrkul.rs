use crate::helpers::{cost, token};
use crate::ids::DEATH_PRIEST_OF_MYRKUL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Death-Priest of Myrkul: Skeletons, Vampires, and Zombies you control get +1/+1.
// At the beginning of your end step, if a creature died this turn, you may pay {1}. If you do, create a 1/1 black Skeleton creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEATH_PRIEST_OF_MYRKUL, "Death-Priest of Myrkul", "{2}{B}{B}", &["Tiefling", "Cleric"], 2, 2)
        .with_ability(Ability::anthem(
            ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().subtype("Skeleton").you_control(),
                ObjectFilter::permanent().subtype("Vampire").you_control(),
                ObjectFilter::permanent().subtype("Zombie").you_control(),
            ]),
            1,
            1,
        ))
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::You),
                Condition::creature_died_this_turn(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::create_tokens(
                        token("afr", token_ids::SKELETON_1_1_BLACK),
                        1,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, if a creature died this turn, you may pay {1}. If you do, create a 1/1 black Skeleton creature token."),
        )
}
