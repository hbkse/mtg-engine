use crate::helpers::*;
use crate::ids::RENEGADE_REAPER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Renegade Reaper: Flying
// When this creature enters, mill four cards. If at least one Angel card is milled this way, you gain 4 life. (To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RENEGADE_REAPER,
        "Renegade Reaper",
        "{2}{B}",
        &["Angel", "Berserker"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }.named("milled"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(
                        // Rule 701.17c: wherever they went.
                        ObjectFilter::in_zone(FilterZone::Any)
                            .among(Objects::named("milled"))
                            .subtype("Angel"),
                    ),
                    n: 1,
                },
                Effect::gain_life(4),
            ),
        ]))
        .with_text("When this creature enters, mill four cards. If at least one Angel card is milled this way, you gain 4 life."),
    )
}
