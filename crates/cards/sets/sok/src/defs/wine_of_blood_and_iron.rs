use crate::helpers::*;
use crate::ids::WINE_OF_BLOOD_AND_IRON;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::TargetSpec;

// Wine of Blood and Iron: {4}: Target creature gets +X/+0 until end of turn, where X is its power. Sacrifice this artifact at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(WINE_OF_BLOOD_AND_IRON, "Wine of Blood and Iron", "{3}")
.with_ability(Ability::activated(vec![mana("{4}")], vec![TargetSpec::creature()], Effect::seq(vec![Effect::Pump { what: Objects::Target(0), power: Amount::Quantity { of: Objects::Target(0), what: Quantity::Power }, toughness: Amount::Fixed(0) }, at_next_end_step(Effect::sacrifice(Objects::This))])).with_text("{4}: Target creature gets +X/+0 until end of turn, where X is its power. Sacrifice this artifact at the beginning of the next end step."))
}
