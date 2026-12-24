use crate::helpers::*;
use crate::ids::SWARMYARD_MASSACRE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Swarmyard Massacre: Create two 1/1 green Squirrel creature tokens. Then each creature that isn't an Insect, Rat, Spider, or Squirrel gets -1/-1 until end of turn for each creature you control that's an Insect, Rat, Spider, or Squirrel.
pub fn card() -> CardDefinition {
    let types = ["Insect", "Rat", "Spider", "Squirrel"];
    // A creature with several of the types counts once (ruling).
    let vermin = types
        .iter()
        .fold(creatures_you_control(), |f, t| f.subtype(t));
    let others = types
        .iter()
        .fold(ObjectFilter::creature(), |f, t| f.not_subtype(t));
    let minus = || Amount::Scaled(Box::new(count(vermin.clone())), -1);
    CardDefinition::sorcery(SWARMYARD_MASSACRE, "Swarmyard Massacre", "{3}{B}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("blb", token_ids::SQUIRREL), 2),
            Effect::Pump {
                what: Objects::Matching(others),
                power: minus(),
                toughness: minus(),
            },
        ]),
    )
}
