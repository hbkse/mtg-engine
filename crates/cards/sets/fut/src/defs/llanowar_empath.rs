use crate::ids::LLANOWAR_EMPATH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Llanowar Empath: When this creature enters, scry 2, then reveal the top card of your library. If it's a creature card, put it into your hand. (To scry 2, look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        LLANOWAR_EMPATH,
        "Llanowar Empath",
        "{3}{G}",
        &["Elf", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::scry(2),
            Effect::Reveal(top()),
            Effect::when(
                Condition::Matches {
                    what: top(),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Creature),
                },
                Effect::ReturnToHand(top()),
            ),
        ]))
        .with_text("When this creature enters, scry 2, then reveal the top card of your library. If it's a creature card, put it into your hand."),
    )
}
