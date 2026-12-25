use crate::helpers::*;
use crate::ids::VEDALKEN_SQUIRREL_WHACKER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::mechanics::dice::RollChange;

// Vedalken Squirrel-Whacker: As this creature enters, roll a six-sided die twice. Its base power becomes the first result and its base toughness becomes the second result.
// If you would roll one or more six-sided dice, instead roll them and you may exchange one result with this creature's base power or base toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_SQUIRREL_WHACKER,
        "Vedalken Squirrel-Whacker",
        "{3}{U}",
        &["Vedalken", "Guest"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rules 614.1c / 208.2b: two rolls, one after the other (ruling).
    .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::seq(vec![
            Effect::roll_die(6, vec![]).named("first"),
            Effect::roll_die(6, vec![]).named("second"),
            Effect::EntersWithPowerToughness {
                power: Amount::named("first"),
                toughness: Amount::named("second"),
            },
        ])),
    }))
    .with_ability(Ability::Static(StaticAbility::ChangesRolls {
        sides: Some(6),
        change: RollChange::ExchangeWithBasePowerOrToughness,
        cost: None,
        once_each_turn: false,
    }))
}
