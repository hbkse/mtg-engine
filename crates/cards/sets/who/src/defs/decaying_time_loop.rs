use crate::ids::DECAYING_TIME_LOOP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Decaying Time Loop: Discard all the cards in your hand, then draw that many cards.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DECAYING_TIME_LOOP, "Decaying Time Loop", "{3}{R}")
        .with_ability(Ability::retrace())
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: None,
                }
                .named("discarded"),
                // "That many": the number discarded (rule 608.2c).
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::named("discarded"),
                },
            ]),
        )
}
