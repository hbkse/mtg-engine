use crate::helpers::*;
use crate::ids::TORCH_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Torch Drake: Flying
// {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TORCH_DRAKE, "Torch Drake", "{3}{U}", &["Drake"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
        )
}
