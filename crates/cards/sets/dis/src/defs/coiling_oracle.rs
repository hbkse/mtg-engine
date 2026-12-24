use crate::ids::COILING_ORACLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Coiling Oracle: When this creature enters, reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put that card into your hand.
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        COILING_ORACLE,
        "Coiling Oracle",
        "{G}{U}",
        &["Snake", "Elf", "Druid"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Reveal(top()),
            Effect::if_else(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                },
                Effect::PutOntoBattlefield {
                    what: top(),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
                Effect::ReturnToHand(top()),
            ),
        ]))
        .with_text("When this creature enters, reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put that card into your hand."),
    )
}
