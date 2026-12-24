use crate::ids::PLANAR_GATE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Planar Gate: Creature spells you cast cost {2} less to cast.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PLANAR_GATE, "Planar Gate", "{6}").with_ability(Ability::Static(
        StaticAbility::cost_reduction_mana(
            ObjectFilter::spell().with_type(CardType::Creature),
            "{2}",
        ),
    ))
}
