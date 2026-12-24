use crate::helpers::*;
use crate::ids::KENTARO_THE_SMILING_CAT;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kentaro, the Smiling Cat: Bushido 1
// You may pay {X} rather than pay the mana cost for Samurai spells you cast, where X is that spell's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KENTARO_THE_SMILING_CAT,
        "Kentaro, the Smiling Cat",
        "{1}{W}",
        &["Human", "Samurai"],
        2,
        1,
    )
    .legendary()
    .with_ability(Ability::bushido(1))
    .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
        spells: ObjectFilter::in_zone(FilterZone::Any).subtype("Samurai"),
        cost: cost("{X}"),
        once_each_turn: false,
        casters: Who::You,
        x_is: Some(Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaValue,
        }),
        other: vec![],
        as_though_flash: false,
    }))
}
