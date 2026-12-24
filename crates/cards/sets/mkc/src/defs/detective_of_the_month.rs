use crate::helpers::*;
use crate::ids::DETECTIVE_OF_THE_MONTH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Detective of the Month: Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the game.)
// As long as you have the city's blessing, Detectives you control can't be blocked.
// Whenever you draw your second card each turn, create a 2/2 white and blue Detective creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DETECTIVE_OF_THE_MONTH,
        "Detective of the Month",
        "{2}{U}",
        &["Human", "Detective"],
        2,
        3,
    )
    .with_ability(Ability::ascend())
    .with_ability(Ability::as_long_as(
        Condition::citys_blessing(),
        StaticAbility::Restriction {
            filter: ObjectFilter::permanent().subtype("Detective").you_control(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            create_detective(1),
        )
        .with_text("Whenever you draw your second card each turn, create a 2/2 white and blue Detective creature token."),
    )
}
