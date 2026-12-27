use crate::ids::DINAS_GUIDANCE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, CardDestination, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dina's Guidance: Search your library for a creature card, reveal it, put it into your hand or graveyard, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DINAS_GUIDANCE, "Dina's Guidance", "{1}{B}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Search {
                shuffle: true,
                filter: ObjectFilter::card_in_library().with_type(Creature),
                max: Amount::Fixed(1),
                together: vec![],
                destination: CardDestination::Stay,
            }
            .named("found"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("found"),
                    n: 1,
                },
                Effect::ChoiceOf(vec![
                    Effect::ReturnToHand(Objects::named("found")).worded("Put it into your hand"),
                    Effect::PutIntoGraveyard(Objects::named("found"))
                        .worded("Put it into your graveyard"),
                ]),
            ),
        ]),
    )
}
