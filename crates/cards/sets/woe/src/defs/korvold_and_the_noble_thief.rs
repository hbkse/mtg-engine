use crate::helpers::*;
use crate::ids::KORVOLD_AND_THE_NOBLE_THIEF;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Korvold and the Noble Thief: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Create a Treasure token.
// III — Exile the top three cards of target opponent's library. You may play those cards this turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        KORVOLD_AND_THE_NOBLE_THIEF,
        "Korvold and the Noble Thief",
        "{3}{R}",
    )
    .with_ability(
        Ability::chapter(
            &[1, 2],
            vec![],
            Effect::create_tokens(token("woe", token_ids::TREASURE), 1),
        )
        .with_text("I, II — Create a Treasure token."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(3)),
                }).named("exiled"),
                Effect::MayPlay {
                    what: Objects::named("exiled"),
                    choose: None,
                    until: PlayUntil::EndOfTurn,
                    free: false,
                    cast_only: false,
                    terms: Default::default(),
                },
            ]),
        )
        .with_text("III — Exile the top three cards of target opponent's library. You may play those cards this turn."),
    )
}
