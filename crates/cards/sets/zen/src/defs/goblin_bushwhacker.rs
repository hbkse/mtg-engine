use crate::helpers::*;
use crate::ids::GOBLIN_BUSHWHACKER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Goblin Bushwhacker: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// When this creature enters, if it was kicked, creatures you control get +1/+0 and gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOBLIN_BUSHWHACKER,
        "Goblin Bushwhacker",
        "{R}",
        &["Goblin", "Warrior"],
        1,
        1,
    )
    .with_ability(Ability::kicker("{R}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::seq(vec![
                pump_team(1, 0),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, if it was kicked, creatures you control get +1/+0 and gain haste until end of turn."),
    )
}
