use crate::helpers::*;
use crate::ids::MICHELANGELO_THE_HEART;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Michelangelo, the Heart: Trample
// Raid (the Fridge) — At the beginning of your second main phase, if you attacked this turn, put a +1/+1 counter on target creature and create a Food token.
// Partner—Character select (You can have two commanders if both have this ability.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MICHELANGELO_THE_HEART,
        "Michelangelo, the Heart",
        "{1}{G}",
        &["Mutant", "Ninja", "Turtle"],
        2,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample, Keyword::Partner])
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::PostcombatMain, Who::You),
            Condition::you_attacked_this_turn(),
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::create_tokens(token("tmc", token_ids::FOOD), 1),
            ]),
        )
        .with_text("Raid (the Fridge) — At the beginning of your second main phase, if you attacked this turn, put a +1/+1 counter on target creature and create a Food token."),
    )
}
