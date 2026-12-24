use crate::ids::SERPENT_BLADE_ASSAILANT;
use mtg_engine_core::ability::{Ability, Keyword::Deathtouch};
use mtg_engine_core::card::CardDefinition;

// Serpent-Blade Assailant: Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another creature, it gains the following ability until end of turn.)
// Deathtouch
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERPENT_BLADE_ASSAILANT,
        "Serpent-Blade Assailant",
        "{2}{G}",
        &["Elf", "Warrior"],
        2,
        1,
    )
    .with_backup(1, vec![Ability::Keyword(Deathtouch)])
}
