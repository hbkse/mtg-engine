use crate::ids::MESA_UNICORN;
use mtg_engine_core::ability::Keyword::Lifelink;
use mtg_engine_core::card::CardDefinition;

// Mesa Unicorn: Lifelink (Damage dealt by this creature also causes you to gain that much life.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MESA_UNICORN, "Mesa Unicorn", "{1}{W}", &["Unicorn"], 2, 2)
        .with_keywords(&[Lifelink])
}
