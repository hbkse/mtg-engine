use crate::helpers::*;
use crate::ids::CRYPT_FEASTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Crypt Feaster: Menace. Threshold — Whenever this creature attacks, if there are seven or more cards in your graveyard, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRYPT_FEASTER, "Crypt Feaster", "{3}{B}", &["Zombie"], 3, 4)
        .with_keywords(&[Menace])
        .with_ability(Ability::triggered_if(
            Trigger::this_attacks(),
            threshold(),
            vec![],
            Effect::Pump {
                what: Objects::This,
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ).with_text("Threshold — Whenever this creature attacks, if there are seven or more cards in your graveyard, this creature gets +2/+0 until end of turn."))
}
