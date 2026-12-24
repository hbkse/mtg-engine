use crate::ids::FLENSERMITE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;

// Flensermite: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLENSERMITE,
        "Flensermite",
        "{1}{B}",
        &["Phyrexian", "Gremlin"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Infect, Keyword::Lifelink])
}
