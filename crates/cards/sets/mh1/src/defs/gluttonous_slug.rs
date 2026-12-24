use crate::ids::GLUTTONOUS_SLUG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Gluttonous Slug: Menace
// Evolve (Whenever a creature you control enters, if that creature has greater power or toughness than this creature, put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLUTTONOUS_SLUG,
        "Gluttonous Slug",
        "{1}{B}",
        &["Slug", "Horror"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(Ability::evolve())
}
