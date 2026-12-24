use crate::helpers::*;
use crate::ids::LENA_SELFLESS_CHAMPION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Lena, Selfless Champion: When Lena enters, create a 1/1 white Soldier creature token for each nontoken creature you control.
// Sacrifice Lena: Creatures you control with power less than Lena's power gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LENA_SELFLESS_CHAMPION,
        "Lena, Selfless Champion",
        "{4}{W}{W}",
        &["Human", "Knight"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::CreateTokens {
            player: PlayerRef::Controller,
            token: Box::new(token("m19", token_ids::SOLDIER_1_1_WHITE)),
            count: count(creatures_you_control().token(false)),
            tapped: false,
            counters: vec![],
            attached_to: None,
        })
        .with_text("When Lena enters, create a 1/1 white Soldier creature token for each nontoken creature you control."),
    )
    .with_ability(
        // Rule 608.2h: Lena's power as she last existed on the battlefield.
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![],
            Effect::gain_keyword(
                Objects::Matching(creatures_you_control().max_power_amount(Amount::Minus(
                    Box::new(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    }),
                    Box::new(Amount::Fixed(1)),
                ))),
                Keyword::Indestructible,
            ),
        )
        .with_text("Sacrifice Lena: Creatures you control with power less than Lena's power gain indestructible until end of turn."),
    )
}
