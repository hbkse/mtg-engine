use crate::helpers::*;
use crate::ids::BAXTER_STOCKMAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Baxter Stockman: When Baxter Stockman enters, create a 1/1 colorless Robot artifact creature token.
// At the beginning of combat on your turn, target artifact creature you control gets +3/+0 and gains first strike and vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BAXTER_STOCKMAN,
        "Baxter Stockman",
        "{3}{U}{R}",
        &["Human", "Scientist"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens(token("tmt", token_ids::ROBOT_1_1_COLORLESS_ARTIFACT), 1),
        )
        .with_text("When Baxter Stockman enters, create a 1/1 colorless Robot artifact creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
            )],
            Effect::seq(vec![
                Effect::pump(0, 3, 0),
                Effect::gain_keyword(Objects::Target(0), Keyword::FirstStrike),
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
            ]),
        )
        .with_text("At the beginning of combat on your turn, target artifact creature you control gets +3/+0 and gains first strike and vigilance until end of turn."),
    )
}
