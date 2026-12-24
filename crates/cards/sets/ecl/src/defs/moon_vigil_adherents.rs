use crate::helpers::*;
use crate::ids::MOON_VIGIL_ADHERENTS;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Moon-Vigil Adherents: Trample
// This creature gets +1/+1 for each creature you control and each creature card in your graveyard.
pub fn card() -> CardDefinition {
    let x = || {
        count(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
            creatures_you_control(),
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_type(CardType::Creature),
        ]))
    };
    CardDefinition::creature(
        MOON_VIGIL_ADHERENTS,
        "Moon-Vigil Adherents",
        "{2}{G}{G}",
        &["Elf", "Druid"],
        0,
        0,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: x(),
        toughness: x(),
    }))
}
