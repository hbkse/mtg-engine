use crate::ids::RUTHLESS_WATERBENDER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Ruthless Waterbender: Waterbend {2}: This creature gets +1/+1 until end of turn. Activate only during your turn. (While paying a waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RUTHLESS_WATERBENDER,
        "Ruthless Waterbender",
        "{1}{B}",
        &["Human", "Soldier", "Ally"],
        1,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![Cost::waterbend("{2}")],
                vec![],
                Effect::pump_self(1, 1),
            )
        })
        .with_text("Waterbend {2}: This creature gets +1/+1 until end of turn. Activate only during your turn."),
    )
}
