use crate::ids::SINDBAD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Sindbad: {T}: Draw a card and reveal it. If it isn't a land card, discard it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SINDBAD, "Sindbad", "{1}{U}", &["Human"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::seq(vec![
                Effect::DrawAndReveal {
                    player: PlayerRef::Controller,
                }
                .named("drawn"),
                // "It" is the card drawn; if the draw was replaced there
                // is none (rule 121.6c).
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("drawn"),
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                    },
                    Effect::DiscardObjects(Objects::named("drawn")),
                ),
            ]),
        )
        .with_text("{T}: Draw a card and reveal it. If it isn't a land card, discard it."),
    )
}
