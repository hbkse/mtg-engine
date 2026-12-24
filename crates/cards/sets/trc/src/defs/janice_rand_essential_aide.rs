use crate::helpers::*;
use crate::ids::JANICE_RAND_ESSENTIAL_AIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, Objects, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Janice Rand, Essential Aide: Whenever a commander you control enters or attacks, put a +1/+1 counter on it, then reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield tapped and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let commander = || ObjectFilter::permanent().commander().you_control();
    CardDefinition::creature(JANICE_RAND_ESSENTIAL_AIDE, "Janice Rand, Essential Aide", "{3}{G}", &["Human", "Advisor"], 3, 3)
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 903.3: nothing is a commander outside Commander.
            Trigger::AnyOf(vec![
                Trigger::enters(commander()),
                Trigger::attacks(commander()),
            ]),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::Triggering),
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
            ]),
        )
        .with_text("Whenever a commander you control enters or attacks, put a +1/+1 counter on it, then reveal cards from the top of your library until you reveal a land card. Put that card onto the battlefield tapped and the rest on the bottom of your library in a random order."),
    )
}
