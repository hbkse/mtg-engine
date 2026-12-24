use crate::ids::OX_OF_AGONAS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::object::CounterKind;

// Ox of Agonas: When this creature enters, discard your hand, then draw three cards.
// Escape—{R}{R}, Exile eight other cards from your graveyard. (You may cast this card from your graveyard for its escape cost.)
// This creature escapes with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(OX_OF_AGONAS, "Ox of Agonas", "{3}{R}{R}", &["Ox"], 4, 2)
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                },
                Effect::draw(3),
            ]))
            .with_text("When this creature enters, discard your hand, then draw three cards."),
        )
        .with_ability(Ability::escape("{R}{R}", 8))
        .with_ability(Ability::escapes_with_counters(
            CounterKind::PlusOnePlusOne,
            1,
        ))
}
