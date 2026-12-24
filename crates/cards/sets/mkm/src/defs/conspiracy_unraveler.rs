use crate::ids::CONSPIRACY_UNRAVELER;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Conspiracy Unraveler: Flying
// You may collect evidence 10 rather than pay the mana cost for spells you cast. (To collect evidence 10, exile cards with total mana value 10 or greater from your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONSPIRACY_UNRAVELER,
        "Conspiracy Unraveler",
        "{5}{U}{U}",
        &["Sphinx", "Detective"],
        6,
        6,
    )
    .with_keywords(&[Flying])
    // Rule 118.9: an alternative cost with no mana, from wherever the
    // spell is cast (X is 0, 107.3; additional costs are still paid).
    .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
        spells: ObjectFilter::in_zone(FilterZone::Any),
        cost: ManaCost::default(),
        once_each_turn: false,
        casters: mtg_engine_core::ability::Who::You,
        x_is: None,
        other: vec![Cost::collect_evidence(10)],
        as_though_flash: false,
    }))
}
