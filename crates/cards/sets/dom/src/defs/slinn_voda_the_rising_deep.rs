use crate::ids::SLINN_VODA_THE_RISING_DEEP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Slinn Voda, the Rising Deep: Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
// When Slinn Voda enters, if it was kicked, return all creatures to their owners' hands except for Merfolk, Krakens, Leviathans, Octopuses, and Serpents.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLINN_VODA_THE_RISING_DEEP,
        "Slinn Voda, the Rising Deep",
        "{6}{U}{U}",
        &["Leviathan"],
        8,
        8,
    )
    .legendary()
    .with_ability(Ability::kicker("{1}{U}"))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::ReturnToHand(Objects::Matching(ObjectFilter::creature().except(
                ObjectFilter::creature()
                    .subtype("Merfolk")
                    .subtype("Kraken")
                    .subtype("Leviathan")
                    .subtype("Octopus")
                    .subtype("Serpent"),
            ))),
        )
        .with_text("When Slinn Voda enters, if it was kicked, return all creatures to their owners' hands except for Merfolk, Krakens, Leviathans, Octopuses, and Serpents."),
    )
}
