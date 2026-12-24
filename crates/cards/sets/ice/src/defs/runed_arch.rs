use crate::helpers::*;
use crate::ids::RUNED_ARCH;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Runed Arch: This artifact enters tapped.
// {X}, {T}, Sacrifice this artifact: X target creatures with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RUNED_ARCH,"Runed Arch","{3}")
.with_ability(Ability::enters_tapped())
.with_ability(Ability::activated(vec![mana("{X}"), Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::creature().max_power(2)).exactly(Amount::X)], Effect::restrict(Objects::EachTarget, Restriction::CantBeBlocked)).with_text("{X}, {T}, Sacrifice this artifact: X target creatures with power 2 or less can't be blocked this turn."))
}
