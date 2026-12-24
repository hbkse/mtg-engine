use crate::ids::U_S_S_VOYAGER_LONE_WANDERER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// U.S.S. Voyager, Lone Wanderer: When U.S.S. Voyager enters, reveal cards from the top of your library until you reveal two land cards. Put those land cards onto the battlefield tapped and the rest on the bottom of your library in a random order.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 8+.)
// 8+ | Flying, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_VOYAGER_LONE_WANDERER,
        "U.S.S. Voyager, Lone Wanderer",
        "{3}{G}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(3, 3)
    .with_ability(
        Ability::when_enters(Effect::RevealUntil {
            player: PlayerRef::Controller,
            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
            destination: CardDestination::BattlefieldTapped,
            rest: RestDestination::BottomOfLibraryRandomOrder,
            count: Some(Amount::Fixed(2)),
            choose: None,
        })
        .with_text("When U.S.S. Voyager enters, reveal cards from the top of your library until you reveal two land cards. Put those land cards onto the battlefield tapped and the rest on the bottom of your library in a random order."),
    )
    .with_ability(Ability::station())
    .station_symbol(
        8,
        vec![
            Ability::Keyword(Keyword::Flying),
            Ability::Keyword(Keyword::Vigilance),
        ],
        true,
    )
}
