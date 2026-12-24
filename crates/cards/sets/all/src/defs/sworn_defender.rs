use crate::helpers::*;
use crate::ids::SWORN_DEFENDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sworn Defender: {1}: This creature's power becomes the toughness of target creature blocking or being blocked by this creature minus 1 until end of turn, and its toughness becomes 1 plus the power of that creature until end of turn.
pub fn card() -> CardDefinition {
    let its = |what: Quantity| Amount::Quantity {
        of: Objects::Target(0),
        what,
    };
    CardDefinition::creature(SWORN_DEFENDER,"Sworn Defender","{2}{W}{W}",&["Human","Knight"],1,3)
.with_ability(
// Rules 608.2h / 613.4b: read once, as the ability resolves.
Ability::activated(vec![mana("{1}")], vec![TargetSpec::object(ObjectFilter::creature().in_combat_with_source())], Effect::SetBasePowerToughness { what: Objects::This, power: Some(Amount::Plus(Box::new(its(Quantity::Toughness)), -1)), toughness: Some(Amount::Plus(Box::new(its(Quantity::Power)), 1)), until_end_of_turn: true }).with_text("{1}: This creature's power becomes the toughness of target creature blocking or being blocked by this creature minus 1 until end of turn, and its toughness becomes 1 plus the power of that creature until end of turn."))
}
