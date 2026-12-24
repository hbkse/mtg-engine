use crate::ids::FIRE_AT_WILL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Fire at Will: Fire at Will deals 3 damage divided as you choose among one, two, or three target attacking or blocking creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRE_AT_WILL, "Fire at Will", "{R/W}{R/W}{R/W}").spell(
        // Rule 601.2d: the division is announced with the targets.
        vec![TargetSpec::object(ObjectFilter::creature().in_combat()).divided_among_at_most(3, 3)],
        Effect::DealDamage {
            from: Objects::This,
            to: DamageTo::EachTarget,
            amount: Amount::Listings,
        },
    )
}
