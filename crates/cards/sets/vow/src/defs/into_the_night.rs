use crate::ids::INTO_THE_NIGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Into the Night: It becomes night. Discard any number of cards, then draw that many cards plus one.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(INTO_THE_NIGHT, "Into the Night", "{3}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::becomes_night(),
            Effect::DiscardAnyNumber {
                player: PlayerRef::Controller,
                max: None,
            }
            .named("discarded"),
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Plus(Box::new(Amount::named("discarded")), 1),
            },
        ]),
    )
}
