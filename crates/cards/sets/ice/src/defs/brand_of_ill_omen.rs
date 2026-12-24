use crate::ids::BRAND_OF_ILL_OMEN;
use mtg_engine_core::ability::{Ability, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Brand of Ill Omen: Enchant creature
// Cumulative upkeep {R} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Enchanted creature's controller can't cast creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        BRAND_OF_ILL_OMEN,
        "Brand of Ill Omen",
        "{3}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::cumulative_upkeep("{R}"))
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::ControllerOfAttached,
        ability: Box::new(StaticAbility::CantCast {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            casters: Who::You,
        }),
    }))
}
