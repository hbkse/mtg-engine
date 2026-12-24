use crate::helpers::*;
use crate::ids::ONDU_CHAMPION;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Ondu Champion: Rally — Whenever this creature or another Ally you control enters, creatures you control gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ONDU_CHAMPION,
        "Ondu Champion",
        "{2}{R}{R}",
        &["Minotaur", "Warrior", "Ally"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Trample),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control gain trample until end of turn."),
    )
}
