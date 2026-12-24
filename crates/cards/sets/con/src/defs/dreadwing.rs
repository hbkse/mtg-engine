use crate::helpers::*;
use crate::ids::DREADWING;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Dreadwing: {1}{U}{R}: This creature gets +3/+0 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DREADWING, "Dreadwing", "{B}", &["Zombie"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{1}{U}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(3),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::This, Keyword::Flying),
            ]),
        )
        .with_text("{1}{U}{R}: This creature gets +3/+0 and gains flying until end of turn."),
    )
}
