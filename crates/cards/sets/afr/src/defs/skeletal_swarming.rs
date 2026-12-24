use crate::helpers::*;
use crate::ids::SKELETAL_SWARMING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::turn::Step;

// Skeletal Swarming: Each Skeleton you control has trample, attacks each combat if able, and gets +X/+0, where X is the number of other Skeletons you control.
// At the beginning of your end step, create a tapped 1/1 black Skeleton creature token. If a creature died this turn, create two of those tokens instead.
pub fn card() -> CardDefinition {
    let skeletons = || creatures_you_control().subtype("Skeleton");
    let tokens = |n: i32| {
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("afr", token_ids::SKELETON_1_1_BLACK),
            Amount::Fixed(n),
        )
        .tokens_tapped()
    };
    CardDefinition::enchantment(SKELETAL_SWARMING, "Skeletal Swarming", "{3}{B}{G}")
        .with_ability(Ability::grant(skeletons(), Keyword::Trample))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: skeletons(),
            restriction: Restriction::AttacksEachCombatIfAble,
        }))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: skeletons(),
            power: count(skeletons().not_affected()),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::End, Who::You),
                vec![],
                Effect::if_else(Condition::creature_died_this_turn(), tokens(2), tokens(1)),
            )
            .with_text("At the beginning of your end step, create a tapped 1/1 black Skeleton creature token. If a creature died this turn, create two of those tokens instead."),
        )
}
