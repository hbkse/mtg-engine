use crate::helpers::*;
use crate::ids::KOR_BLADEWHIRL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Kor Bladewhirl: Rally — Whenever this creature or another Ally you control enters, creatures you control gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KOR_BLADEWHIRL,
        "Kor Bladewhirl",
        "{1}{W}",
        &["Kor", "Soldier", "Ally"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::FirstStrike,
            ),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control gain first strike until end of turn."),
    )
}
