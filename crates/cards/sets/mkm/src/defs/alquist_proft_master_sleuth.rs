use crate::helpers::*;
use crate::ids::ALQUIST_PROFT_MASTER_SLEUTH;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Alquist Proft, Master Sleuth: Vigilance
// When Alquist Proft enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {X}{W}{U}{U}, {T}, Sacrifice a Clue: You draw X cards and gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ALQUIST_PROFT_MASTER_SLEUTH,
        "Alquist Proft, Master Sleuth",
        "{1}{W}{U}",
        &["Human", "Detective"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When Alquist Proft enters, investigate."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{X}{W}{U}{U}"),
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Clue").you_control()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        )
        .with_text("{X}{W}{U}{U}, {T}, Sacrifice a Clue: You draw X cards and gain X life."),
    )
}
