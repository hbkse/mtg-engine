use crate::ids::DEADLY_COVER_UP;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, SharedQuality};

// Deadly Cover-Up: As an additional cost to cast this spell, you may collect evidence 6.
// Destroy all creatures. If evidence was collected, exile a card from an opponent's graveyard. Then search its owner's graveyard, hand, and library for any number of cards with that name and exile them. That player shuffles, then draws a card for each card exiled from their hand this way.
pub fn card() -> CardDefinition {
    // Rule 608.2c: "exiled from their hand this way".
    let from_hand = Amount::CountEvents {
        event: EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Hand)
            .to(FilterZone::Exile),
        window: Window::ThisResolution,
    };
    CardDefinition::sorcery(DEADLY_COVER_UP, "Deadly Cover-Up", "{3}{B}{B}")
        .with_ability(Ability::OptionalAdditionalCost(Cost::collect_evidence(6)))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::Destroy(Objects::Matching(ObjectFilter::creature())),
                Effect::when(
                    Condition::AdditionalCostPaid,
                    Effect::seq(vec![
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::GraveyardOf(PlayerRef::EachOpponent),
                            filter: ObjectFilter::card_in_graveyard(),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Exile,
                            rest: RestDestination::Stay,
                            together: vec![],
                        }
                        .named("taken"),
                        // "Its owner": only once a card was exiled (none
                        // with an empty graveyard: no search, no shuffle).
                        Effect::when(
                            Condition::AmountAtLeast {
                                amount: Amount::named("taken"),
                                n: 1,
                            },
                            Effect::seq(vec![
                                // Rule 608.2h: its owner's zones, any card with that name.
                                Effect::ChooseCards {
                                    chooser: PlayerRef::Controller,
                                    from: CardSource::Several(vec![
                                        CardSource::GraveyardOf(PlayerRef::EachOpponent),
                                        CardSource::HandOf(PlayerRef::EachOpponent),
                                        CardSource::LibraryOf(PlayerRef::EachOpponent),
                                    ]),
                                    filter: ObjectFilter::in_zone(FilterZone::Any).shares(
                                        SharedQuality::Name,
                                        ObjectFilter::in_zone(FilterZone::Exile)
                                            .among(Objects::named("taken")),
                                    ),
                                    min: 0,
                                    max: u32::MAX,
                                    destination: CardDestination::Exile,
                                    rest: RestDestination::ShuffleLibrary,
                                    together: vec![],
                                },
                                Effect::DrawCards {
                                    player: PlayerRef::EachOpponent,
                                    count: from_hand,
                                },
                            ]),
                        ),
                    ]),
                ),
            ]),
        )
}
