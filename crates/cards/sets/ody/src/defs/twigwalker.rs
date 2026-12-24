use crate::helpers::*;
use crate::ids::TWIGWALKER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Twigwalker: {1}{G}, Sacrifice this creature: Two target creatures each get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TWIGWALKER, "Twigwalker", "{2}{G}", &["Insect"], 2, 2)
    .with_ability(Ability::activated(vec![mana("{1}{G}"), Cost::SacrificeThis], vec![TargetSpec::creature(), TargetSpec::creature()], Effect::pump(Objects::EachTarget, 2, 2)).with_text("{1}{G}, Sacrifice this creature: Two target creatures each get +2/+2 until end of turn."))
}
