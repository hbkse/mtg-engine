use crate::helpers::*;
use crate::ids::SEARCH_THE_CITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Search the City: When this enchantment enters, exile the top five cards of your library.
// Whenever you play a card with the same name as one of the exiled cards, you may put one of those cards with that name into its owner's hand. Then if there are no cards exiled with this enchantment, sacrifice it. If you do, take an extra turn after this one.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::card_in_exile().exiled_with_source();
    CardDefinition::enchantment(SEARCH_THE_CITY, "Search the City", "{4}{U}")
        .with_ability(
            Ability::when_enters(Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(5),
                filter: ObjectFilter::in_zone(FilterZone::Any),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::ExileWithSource,
                rest: RestDestination::Stay,
                together: vec![],
            })
            .with_text("When this enchantment enters, exile the top five cards of your library."),
        )
        .with_ability(
            Ability::triggered(
                // Rule 108.2: a cast copy of a card isn't a card.
                Trigger::AnyOf(vec![
                    Trigger::casts(
                        Who::You,
                        ObjectFilter::spell()
                            .represented_by_card()
                            .shares(SharedQuality::Name, exiled()),
                    ),
                    Trigger::On(
                        EventFilter::new(EventKind::LandPlayed)
                            .by(Who::You)
                            .object(ObjectFilter::permanent().shares(SharedQuality::Name, exiled())),
                    ),
                ]),
                vec![],
                Effect::seq(vec![
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            Effect::choose_objects(
                                PlayerRef::Controller,
                                exiled().same_name_as(Objects::Triggering),
                                1,
                            ).named("chosen"),
                            Effect::ReturnToHand(Objects::named("chosen")),
                        ])),
                    },
                    Effect::when(
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: count(exiled()),
                            n: 1,
                        })),
                        Effect::seq(vec![
                            Effect::sacrifice(Objects::This),
                            Effect::when(
                                Condition::YouSacrificedThisWay,
                                Effect::ExtraTurn {
                                    player: PlayerRef::Controller,
                                    rules: vec![],
                                },
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("Whenever you play a card with the same name as one of the exiled cards, you may put one of those cards with that name into its owner's hand. Then if there are no cards exiled with this enchantment, sacrifice it. If you do, take an extra turn after this one."),
        )
}
