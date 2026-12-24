use crate::ids::CHANGELING_HERO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Changeling Hero: Changeling (This card is every creature type.)
// Champion a creature (When this enters, sacrifice it unless you exile another creature you control. When this leaves the battlefield, that card returns to the battlefield.)
// Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANGELING_HERO,
        "Changeling Hero",
        "{4}{W}",
        &["Shapeshifter"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Lifelink])
    .champion(ObjectFilter::creature(), "a creature")
}
