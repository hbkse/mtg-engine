use crate::ids::RETRACED_IMAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Retraced Image: Reveal a card in your hand, then put that card onto the battlefield if it has the same name as a permanent.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETRACED_IMAGE, "Retraced Image", "{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::card_in_hand().you_own(),
                1,
            )
            .named("chosen"),
            Effect::Reveal(Objects::named("chosen")),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("chosen"),
                    filter: ObjectFilter::card_in_hand()
                        .shares(SharedQuality::Name, ObjectFilter::permanent()),
                },
                Effect::put_onto_battlefield(Objects::named("chosen")),
            ),
        ]),
    )
}
