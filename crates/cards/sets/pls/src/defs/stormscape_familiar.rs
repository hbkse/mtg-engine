use crate::ids::STORMSCAPE_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Stormscape Familiar: Flying
// White spells and black spells you cast cost {1} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMSCAPE_FAMILIAR,
        "Stormscape Familiar",
        "{1}{U}",
        &["Bird"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 118.7a.
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell()
            .color(Color::White)
            .color(Color::Black),
        amount: 1,
        per: None,
    }))
}
