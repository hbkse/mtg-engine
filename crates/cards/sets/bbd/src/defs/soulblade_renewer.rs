use crate::ids::SOULBLADE_RENEWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Soulblade Renewer: Partner with Soulblade Corrupter (When this creature enters, target player may put Soulblade Corrupter into their hand from their library, then shuffle.)
// When this creature enters, support 2. (Put a +1/+1 counter on each of up to two other target creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOULBLADE_RENEWER,
        "Soulblade Renewer",
        "{4}{G}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    // Rule 702.124j.
    .partner_with("Soulblade Corrupter")
    // Rule 701.41a.
    .with_ability(Ability::support_on_enter(2))
}
