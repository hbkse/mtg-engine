use crate::helpers::*;
use crate::ids::GOBLIN_KABOOMIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Goblin Kaboomist: At the beginning of your upkeep, create a colorless artifact token named Land Mine with "{R}, Sacrifice this token: This token deals 2 damage to target attacking creature without flying." Then flip a coin. If you lose the flip, this creature deals 2 damage to itself.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_KABOOMIST,
        "Goblin Kaboomist",
        "{1}{R}",
        &["Goblin", "Warrior"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("m15", token_ids::LAND_MINE), 1),
                // Rule 705.2.
                Effect::flip_coin(
                    None,
                    Some(Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Each(ObjectFilter::attached_self()),
                        amount: Amount::Fixed(2),
                    }),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, create a colorless artifact token named Land Mine with \"{R}, Sacrifice this token: This token deals 2 damage to target attacking creature without flying.\" Then flip a coin. If you lose the flip, this creature deals 2 damage to itself."),
    )
}
