use crate::helpers::*;
use crate::ids::COMPLEATED_HUNTMASTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Compleated Huntmaster: {1}, {T}, Sacrifice another creature or artifact: Incubate 3. (Create an Incubator token with three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        COMPLEATED_HUNTMASTER,
        "Compleated Huntmaster",
        "{2}{B}",
        &["Phyrexian", "Elf", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::Tap,
                Cost::SacrificeMatching(artifact_or_creature().you_control().other()),
            ],
            vec![],
            Effect::incubate(Amount::Fixed(3)),
        )
        .with_text("{1}, {T}, Sacrifice another creature or artifact: Incubate 3."),
    )
}
