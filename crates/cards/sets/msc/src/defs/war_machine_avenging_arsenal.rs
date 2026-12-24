use crate::helpers::*;
use crate::ids::WAR_MACHINE_AVENGING_ARSENAL;
use mtg_engine_core::ability::Keyword::{DoubleStrike, Flying};
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// War Machine, Avenging Arsenal: Flying
// Whenever War Machine attacks, attacking modified creatures you control gain double strike until end of turn. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WAR_MACHINE_AVENGING_ARSENAL,
        "War Machine, Avenging Arsenal",
        "{4}{R}",
        &["Human", "Hero"],
        3,
        5,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().attacking().modified(true)),
                DoubleStrike,
            ),
        )
        .with_text("Whenever War Machine attacks, attacking modified creatures you control gain double strike until end of turn."),
    )
}
