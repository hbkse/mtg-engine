use crate::ids::ETHERSWORN_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Ethersworn Sphinx: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
// Cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card with lesser mana value. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHERSWORN_SPHINX,
        "Ethersworn Sphinx",
        "{7}{W}{U}",
        &["Sphinx"],
        4,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().with_type(CardType::Artifact),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::cascade())
}
