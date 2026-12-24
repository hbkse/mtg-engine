use crate::helpers::*;
use crate::ids::LANTERN_SCOUT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Lantern Scout: Rally — Whenever this creature or another Ally you control enters, creatures you control gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LANTERN_SCOUT,
        "Lantern Scout",
        "{2}{W}",
        &["Human", "Scout", "Ally"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control()),
                Keyword::Lifelink,
            ),
        )
        .with_text("Rally — Whenever this creature or another Ally you control enters, creatures you control gain lifelink until end of turn."),
    )
}
