use crate::helpers::*;
use crate::ids::KELDON_STRIKE_TEAM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Haste, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Keldon Strike Team: Kicker {1}{W} (You may pay an additional {1}{W} as you cast this spell.)
// When this creature enters, if it was kicked, create two 1/1 white Soldier creature tokens.
// As long as this creature entered this turn, creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KELDON_STRIKE_TEAM,
        "Keldon Strike Team",
        "{2}{R}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_ability(Ability::kicker("{1}{W}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 2),
        )
        .with_text("When this creature enters, if it was kicked, create two 1/1 white Soldier creature tokens."),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().entered_zone_this_turn(),
        },
        StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::Keyword(Haste)),
        },
    ))
}
