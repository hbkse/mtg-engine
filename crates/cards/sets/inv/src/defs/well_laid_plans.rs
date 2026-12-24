use crate::ids::WELL_LAID_PLANS;
use mtg_engine_core::ability::{Ability, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Well-Laid Plans: Prevent all damage that would be dealt to a creature by another creature if they share a color.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(WELL_LAID_PLANS, "Well-Laid Plans", "{2}{U}").with_ability(
        Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::creature()),
            to_player: None,
            from: Some(ObjectFilter::creature().not_affected().shares(
                SharedQuality::Color,
                ObjectFilter::in_zone(FilterZone::Any).affected(),
            )),
            amount: PreventionAmount::All,
            then: None,
        }),
    )
}
