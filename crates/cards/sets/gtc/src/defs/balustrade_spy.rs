use crate::ids::BALUSTRADE_SPY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Balustrade Spy: Flying
// When this creature enters, target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALUSTRADE_SPY,
        "Balustrade Spy",
        "{3}{B}",
        &["Vampire", "Rogue"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::RevealUntil {
                player: PlayerRef::Target(0),
                filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                destination: CardDestination::Graveyard,
                rest: RestDestination::Graveyard,
                count: None,
                choose: None,
            },
        )
        .with_text("When this creature enters, target player reveals cards from the top of their library until they reveal a land card, then puts those cards into their graveyard."),
    )
}
