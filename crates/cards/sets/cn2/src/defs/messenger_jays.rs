use crate::ids::MESSENGER_JAYS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Messenger Jays: Flying
// Council's dilemma — When this creature enters, starting with you, each player votes for feather or quill. Put a +1/+1 counter on this creature for each feather vote and draw a card for each quill vote. For each card drawn this way, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MESSENGER_JAYS, "Messenger Jays", "{4}{U}", &["Bird"], 2, 1)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::vote(&["feather", "quill"]),
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::votes(0),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::votes(1),
                }
                .named("drawn"),
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::named("drawn")),
                },
            ]))
            .with_text("Council's dilemma — When this creature enters, starting with you, each player votes for feather or quill. Put a +1/+1 counter on this creature for each feather vote and draw a card for each quill vote. For each card drawn this way, discard a card."),
        )
}
