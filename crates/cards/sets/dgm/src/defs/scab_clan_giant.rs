use crate::helpers::*;
use crate::ids::SCAB_CLAN_GIANT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Scab-Clan Giant: When this creature enters, it fights target creature an opponent controls chosen at random.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCAB_CLAN_GIANT,
        "Scab-Clan Giant",
        "{4}{R}{G}",
        &["Giant", "Warrior"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature()).at_random()],
            // Rule 701.14a: fight.
            Effect::Fight {
                a: Objects::This,
                b: Objects::Target(0),
            },
        )
        .with_text("When this creature enters, it fights target creature an opponent controls chosen at random."),
    )
}
