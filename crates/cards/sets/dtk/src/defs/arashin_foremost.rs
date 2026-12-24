use crate::helpers::*;
use crate::ids::ARASHIN_FOREMOST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arashin Foremost: Double strike
// Whenever this creature enters or attacks, another target Warrior creature you control gains double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARASHIN_FOREMOST,
        "Arashin Foremost",
        "{1}{W}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![TargetSpec::object(
                creatures_you_control().subtype("Warrior").other(),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::DoubleStrike),
        )
        .with_text("Whenever this creature enters or attacks, another target Warrior creature you control gains double strike until end of turn."),
    )
}
