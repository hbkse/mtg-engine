use crate::helpers::*;
use crate::ids::HEARTLESS_SUMMONING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Heartless Summoning: Creature spells you cast cost {2} less to cast.
// Creatures you control get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEARTLESS_SUMMONING, "Heartless Summoning", "{1}{B}")
        .with_ability(Ability::Static(StaticAbility::CostReduction {
            spells: ObjectFilter::spell().with_type(CardType::Creature),
            amount: 2,
            per: None,
        }))
        .with_ability(Ability::anthem(creatures_you_control(), -1, -1))
}
