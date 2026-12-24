use crate::helpers::*;
use crate::ids::REALITY_SCRAMBLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Reality Scramble: Put target permanent you own on the bottom of your library. Reveal cards from the top of your library until you reveal a card that shares a card type with that permanent. Put that card onto the battlefield and the rest on the bottom of your library in a random order.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REALITY_SCRAMBLE, "Reality Scramble", "{2}{R}{R}")
        .with_ability(Ability::retrace())
        .spell(
            vec![TargetSpec::object(ObjectFilter::permanent().you_own())],
            Effect::seq(vec![
                Effect::PutIntoLibrary {
                    what: Objects::Target(0),
                    position: LibraryPosition::Bottom,
                },
                Effect::RevealUntil {
                    player: PlayerRef::Controller,
                    // Rule 608.2h: the card types of the permanent as it
                    // last existed (the ruling).
                    filter: ObjectFilter::card_in_library().shares(
                        SharedQuality::CardType,
                        ObjectFilter::permanent().with(Predicate::IsTarget(0)),
                    ),
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    count: None,
                    choose: None,
                },
            ]),
        )
}
