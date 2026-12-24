use crate::ids::GARGANTUAN_LEECH;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Gargantuan Leech: This spell costs {1} less to cast for each Cave you control and each Cave card in your graveyard.
// Lifelink
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARGANTUAN_LEECH,
        "Gargantuan Leech",
        "{7}{B}",
        &["Leech"],
        5,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: Some(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            ObjectFilter::permanent().you_control().subtype("Cave"),
            ObjectFilter::card_in_graveyard().you_own().subtype("Cave"),
        ])),
        condition: None,
    })
    .with_keywords(&[Lifelink])
}
