use crate::helpers::*;
use crate::ids::PARALLEL_THOUGHTS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Parallel Thoughts: When this enchantment enters, search your library for seven cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library.
// If you would draw a card, you may instead put the top card of the pile you exiled into your hand.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PARALLEL_THOUGHTS, "Parallel Thoughts", "{3}{U}{U}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Library,
                    filter: ObjectFilter::card_in_library(),
                    min: 7,
                    max: 7,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("found"),
                // The pile is shuffled and nobody may look at it (rule 406.3), so its top
                // card is one of its cards at random, chosen when it's taken.
                Effect::ExileFaceDownWithSource(Objects::named("found")),
                Effect::ShufflePile(Objects::ExiledWithThis),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]))
            .with_text("When this enchantment enters, search your library for seven cards, exile them in a face-down pile, and shuffle that pile. Then shuffle your library."),
        )
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Optional(Box::new(Instead::Effect(Box::new(Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::ExiledWithThis,
                    filter: ObjectFilter::card_in_exile(),
                    count: 1,
                }
                .named("top"),
                Effect::ReturnToHand(Objects::named("top")),
            ]))))),
        }))
}
