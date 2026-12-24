use crate::helpers::*;
use crate::ids::FIST_OF_SUNS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Fist of Suns: You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(FIST_OF_SUNS, "Fist of Suns", "{3}").with_ability(Ability::Static(
        StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::in_zone(FilterZone::Any),
            cost: cost("{W}{U}{B}{R}{G}"),
            once_each_turn: false,
            casters: Who::You,
            x_is: None,
            other: vec![],
            as_though_flash: false,
        },
    ))
}
