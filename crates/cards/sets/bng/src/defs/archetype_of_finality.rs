use crate::ids::ARCHETYPE_OF_FINALITY;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Archetype of Finality: Creatures you control have deathtouch.
// Creatures your opponents control lose deathtouch and can't have or gain deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHETYPE_OF_FINALITY,
        "Archetype of Finality",
        "{4}{B}{B}",
        &["Gorgon"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(Ability::grant(
        ObjectFilter::creature().you_control(),
        Keyword::Deathtouch,
    ))
    .with_ability(Ability::Static(StaticAbility::CantHaveKeyword {
        filter: ObjectFilter::creature().opponent_controls(),
        keyword: Keyword::Deathtouch,
    }))
}
