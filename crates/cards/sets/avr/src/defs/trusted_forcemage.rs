use crate::ids::TRUSTED_FORCEMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Trusted Forcemage: Soulbond (You may pair this creature with another unpaired creature when either enters. They remain paired for as long as you control both of them.)
// As long as this creature is paired with another creature, each of those creatures gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRUSTED_FORCEMAGE,
        "Trusted Forcemage",
        "{2}{G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .soulbond()
    .with_ability(Ability::paired_creatures_get(1, 1))
}
