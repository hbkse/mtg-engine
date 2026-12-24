use crate::helpers::*;
use crate::ids::ROOFTOP_STORM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Rooftop Storm: You may pay {0} rather than pay the mana cost for Zombie creature spells you cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROOFTOP_STORM, "Rooftop Storm", "{5}{U}").with_ability(
        Ability::Static(StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::in_zone(FilterZone::Any)
                .with_type(CardType::Creature)
                .subtype("Zombie"),
            cost: cost("{0}"),
            once_each_turn: false,
            casters: mtg_engine_core::ability::Who::You,
            x_is: None,
            other: vec![],
            as_though_flash: false,
        }),
    )
}
