use crate::ids::SCORCH_RIDER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Scorch Rider: Kicker {1}{R}
// When this creature enters, if it was kicked, it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCORCH_RIDER,
        "Scorch Rider",
        "{3}{R}",
        &["Human", "Warrior"],
        4,
        3,
    )
    .with_ability(Ability::kicker("{1}{R}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text(
            "When this creature enters, if it was kicked, it gains haste until end of turn.",
        ),
    )
}
