use crate::helpers::*;
use crate::ids::CRYPT_RIPPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Crypt Ripper: Haste
// {B}: This creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPT_RIPPER, "Crypt Ripper", "{2}{B}{B}", &["Shade"], 2, 2)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::activated(
                vec![mana("{B}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("{B}: This creature gets +1/+1 until end of turn."),
        )
}
