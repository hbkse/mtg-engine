use crate::helpers::*;
use crate::ids::DAWNHAND_EULOGIST;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Dawnhand Eulogist: Menace (This creature can't be blocked except by two or more creatures.)
// When this creature enters, mill three cards. Then if there is an Elf card in your graveyard, each opponent loses 2 life and you gain 2 life. (To mill three cards, put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAWNHAND_EULOGIST,
        "Dawnhand Eulogist",
        "{3}{B}",
        &["Elf", "Warlock"],
        3,
        3,
    )
    .with_keywords(&[Menace])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(ObjectFilter::card_in_graveyard().you_own().subtype("Elf")),
                    n: 1,
                },
                drain(2),
            ),
        ]))
        .with_text("When this creature enters, mill three cards. Then if there is an Elf card in your graveyard, each opponent loses 2 life and you gain 2 life."),
    )
}
