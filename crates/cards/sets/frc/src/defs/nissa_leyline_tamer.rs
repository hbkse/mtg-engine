use crate::helpers::*;
use crate::ids::NISSA_LEYLINE_TAMER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Nissa, Leyline Tamer: Deathtouch, vigilance
// Landfall — Whenever a land you control enters, draw a card. Then if this is the first time this ability has resolved this turn, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NISSA_LEYLINE_TAMER,
        "Nissa, Leyline Tamer",
        "{3}{W}{U}{B}{R}",
        &["Elf", "Wizard"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch, Keyword::Vigilance])
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 1,
                    },
                    Effect::RevealUntil {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        count: None,
                        choose: None,
                    },
                ),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, draw a card. Then if this is the first time this ability has resolved this turn, reveal cards from the top of your library until you reveal a creature card. Put that card onto the battlefield and the rest on the bottom of your library in a random order."),
    )
}
