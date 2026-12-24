use crate::ids::DOC_AURLOCK_GRIZZLED_GENIUS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Doc Aurlock, Grizzled Genius: Spells you cast from your graveyard or from exile cost {2} less to cast.
// Plotting cards from your hand costs {2} less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOC_AURLOCK_GRIZZLED_GENIUS,
        "Doc Aurlock, Grizzled Genius",
        "{G}{U}",
        &["Bear", "Druid"],
        2,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().any_of(vec![
            ObjectFilter::spell()
                .cast_from(FilterZone::Graveyard)
                .you_own(),
            ObjectFilter::spell().cast_from(FilterZone::Exile),
        ]),
        amount: 2,
        per: None,
    }))
    // Rules 702.170e / 118.7a.
    .with_ability(Ability::Static(
        StaticAbility::plotting_from_hand_costs_less(2),
    ))
}
