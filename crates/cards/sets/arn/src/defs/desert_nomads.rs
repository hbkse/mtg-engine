use crate::ids::DESERT_NOMADS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Desert Nomads: Desertwalk
// Prevent all damage that would be dealt to this creature by Deserts.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DESERT_NOMADS,
        "Desert Nomads",
        "{2}{R}",
        &["Human", "Nomad"],
        2,
        2,
    )
    .with_ability(Ability::landwalk(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .subtype("Desert"),
    ))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        then: None,
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: Some(ObjectFilter::in_zone(FilterZone::Any).subtype("Desert")),
        to_player: None,
        amount: Default::default(),
    }))
}
