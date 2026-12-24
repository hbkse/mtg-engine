use crate::helpers::*;
use crate::ids::CHASM_GUIDE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Chasm Guide: Rally — Whenever this creature or another Ally you control enters, creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHASM_GUIDE,
        "Chasm Guide",
        "{3}{R}",
        &["Goblin", "Scout", "Ally"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control gain haste until end of turn."),
    )
}
