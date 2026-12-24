use crate::helpers::*;
use crate::ids::FLESHFORMER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Fleshformer: {W}{U}{B}{R}{G}: This creature gets +2/+2 and gains fear until end of turn. Target creature gets -2/-2 until end of turn. Activate only during your turn. (A creature with fear can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLESHFORMER,
        "Fleshformer",
        "{2}{B}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .with_ability(
        activated(
            vec![mana("{W}{U}{B}{R}{G}")],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                Effect::gain_keyword(Objects::This, Keyword::Fear),
                Effect::pump(0, -2, -2),
            ]),
            false,
            false,
            Some(Condition::YourTurn),
        )
        .with_text("{W}{U}{B}{R}{G}: This creature gets +2/+2 and gains fear until end of turn. Target creature gets -2/-2 until end of turn. Activate only during your turn. (A creature with fear can't be blocked except by artifact creatures and/or black creatures.)"),
    )
}
