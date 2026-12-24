use crate::ids::FIREMAW_KAVU;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Firemaw Kavu: Echo {5}{R} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, it deals 2 damage to target creature.
// When this creature leaves the battlefield, it deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIREMAW_KAVU, "Firemaw Kavu", "{5}{R}", &["Kavu"], 4, 2)
        .with_ability(Ability::echo("{5}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature()],
                Effect::damage(2, 0),
            )
            .with_text("When this creature enters, it deals 2 damage to target creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
                vec![TargetSpec::creature()],
                Effect::damage(4, 0),
            )
            .with_text(
                "When this creature leaves the battlefield, it deals 4 damage to target creature.",
            ),
        )
}
