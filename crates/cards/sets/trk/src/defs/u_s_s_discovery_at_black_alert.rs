use crate::ids::U_S_S_DISCOVERY_AT_BLACK_ALERT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// U.S.S. Discovery, at Black Alert: Whenever U.S.S. Discovery enters or attacks, discover 5. (Exile cards from the top of your library until you exile a nonland card with mana value 5 or less. Cast it without paying its mana cost or put it into your hand. Put the rest on the bottom in a random order.)
// Station
// 6+ | Flying
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        U_S_S_DISCOVERY_AT_BLACK_ALERT,
        "U.S.S. Discovery, at Black Alert",
        "{3}{G}{G}",
    )
    .legendary()
    .with_subtypes(&["Spacecraft"])
    .with_pt(5, 5)
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::discover(PlayerRef::Controller, Amount::Fixed(5)),
        )
        .with_text("Whenever U.S.S. Discovery enters or attacks, discover 5."),
    )
    .with_ability(Ability::station())
    .station_symbol(6, vec![Ability::Keyword(Keyword::Flying)], true)
}
