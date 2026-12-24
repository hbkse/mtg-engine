use crate::helpers::*;
use crate::ids::RESOLUTE_BLADEMASTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Resolute Blademaster: Rally — Whenever this creature or another Ally you control enters, creatures you control gain double strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESOLUTE_BLADEMASTER,
        "Resolute Blademaster",
        "{3}{R}{W}",
        &["Human", "Soldier", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::DoubleStrike,
            ),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control gain double strike until end of turn."),
    )
}
