use crate::helpers::*;
use crate::ids::PERPETUAL_TIMEPIECE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Perpetual Timepiece: {T}: Mill two cards. (Put the top two cards of your library into your graveyard.)
// {2}, Exile this artifact: Shuffle any number of target cards from your graveyard into your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PERPETUAL_TIMEPIECE, "Perpetual Timepiece", "{2}")
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(2),
                },
            )
            .with_text("{T}: Mill two cards. (Put the top two cards of your library into your graveyard.)"),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::ExileThis],
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).any_number()],
                // Rule 701.24: shuffled even when no card was chosen.
                Effect::PutIntoLibrary {
                    what: Objects::EachTarget,
                    position: LibraryPosition::Shuffled,
                },
            )
            .with_text("{2}, Exile this artifact: Shuffle any number of target cards from your graveyard into your library."),
        )
}
