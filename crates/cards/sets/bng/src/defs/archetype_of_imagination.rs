use crate::ids::ARCHETYPE_OF_IMAGINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Archetype of Imagination: Creatures you control have flying.
// Creatures your opponents control lose flying and can't have or gain flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHETYPE_OF_IMAGINATION,
        "Archetype of Imagination",
        "{4}{U}{U}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control(),
        Keyword::Flying,
    ))
    .with_ability(Ability::Static(StaticAbility::CantHaveKeyword {
        filter: ObjectFilter::creature().opponent_controls(),
        keyword: Keyword::Flying,
    }))
}
