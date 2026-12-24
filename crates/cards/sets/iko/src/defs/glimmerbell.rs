use crate::helpers::*;
use crate::ids::GLIMMERBELL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Glimmerbell: Flying
// {1}{U}: Untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLIMMERBELL,
        "Glimmerbell",
        "{1}{U}",
        &["Elemental", "Jellyfish"],
        1,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{1}{U}")], vec![], Effect::Untap(Objects::This))
            .with_text("{1}{U}: Untap this creature."),
    )
}
