use crate::ids::TARMOGOYF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Tarmogoyf: Tarmogoyf's power is equal to the number of card types among cards in all graveyards and its toughness is equal to that number plus 1.
pub fn card() -> CardDefinition {
    {
        let types = || mtg_engine_core::effect::Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Graveyard)),
            what: mtg_engine_core::effect::Aggregate::DistinctCardTypes,
        };
        CardDefinition::creature(TARMOGOYF, "Tarmogoyf", "{1}{G}", &["Lhurgoyf"], 0, 0)
            .star_pt(true, true)
            .with_ability(Ability::Static(
                mtg_engine_core::ability::StaticAbility::CharacteristicPowerToughness {
                    power: types(),
                    toughness: mtg_engine_core::effect::Amount::Plus(Box::new(types()), 1),
                },
            ))
    }
}
