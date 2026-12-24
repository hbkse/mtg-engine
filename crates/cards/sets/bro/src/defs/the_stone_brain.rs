use crate::helpers::*;
use crate::ids::THE_STONE_BRAIN;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The Stone Brain: {2}, {T}, Exile The Stone Brain: Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards with that name and exile them. That player shuffles, then draws a card for each card exiled from their hand this way. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    // Rule 608.2c: "exiled from their hand this way".
    let from_hand = Amount::CountEvents {
        event: EventFilter::new(EventKind::ZoneChange)
            .from(FilterZone::Hand)
            .to(FilterZone::Exile),
        window: Window::ThisResolution,
    };
    CardDefinition::artifact(THE_STONE_BRAIN, "The Stone Brain", "{2}")
        .legendary()
        .with_ability(
            Ability::Activated(ActivatedAbility {
                sorcery_speed: true,
                ..ActivatedAbility::new(
                    vec![mana("{2}"), Cost::Tap, Cost::ExileThis],
                    vec![TargetSpec::opponent()],
                    Effect::seq(vec![
                        Effect::ChooseCardName(EnterChoiceKind::CardName),
                        // "That name": the one chosen as this resolves
                        // (rule 608.2d), kept by the resolution though The
                        // Brain was exiled to pay the cost.
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::Several(vec![
                                CardSource::GraveyardOf(PlayerRef::Target(0)),
                                CardSource::HandOf(PlayerRef::Target(0)),
                                CardSource::LibraryOf(PlayerRef::Target(0)),
                            ]),
                            filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                            min: 0,
                            max: 4,
                            destination: CardDestination::Exile,
                            rest: RestDestination::ShuffleLibrary,
                            together: vec![],
                        },
                        Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: from_hand,
                        },
                    ]),
                )
            })
            .with_text("{2}, {T}, Exile The Stone Brain: Choose a card name. Search target opponent's graveyard, hand, and library for up to four cards with that name and exile them. That player shuffles, then draws a card for each card exiled from their hand this way. Activate only as a sorcery."),
        )
}
