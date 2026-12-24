use crate::helpers::*;
use crate::ids::FIREHOOF_CAVALRY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Firehoof Cavalry: {3}{R}: This creature gets +2/+0 and gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREHOOF_CAVALRY,
        "Firehoof Cavalry",
        "{W}",
        &["Human", "Berserker"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}")],
            vec![],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::This, Keyword::Trample),
            ]),
        )
        .with_text("{3}{R}: This creature gets +2/+0 and gains trample until end of turn."),
    )
}
