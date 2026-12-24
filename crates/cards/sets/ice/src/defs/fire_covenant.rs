use crate::ids::FIRE_COVENANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fire Covenant: As an additional cost to cast this spell, pay X life.
// Fire Covenant deals X damage divided as you choose among any number of target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIRE_COVENANT, "Fire Covenant", "{1}{B}{R}")
        .with_ability(Ability::AdditionalCost(Cost::PayXLife))
        .spell(
            // Rule 601.2d: the division is announced with the targets.
            vec![TargetSpec::creature().divided_x()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
