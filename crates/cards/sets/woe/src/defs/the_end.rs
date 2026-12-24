use crate::ids::THE_END;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// The End: This spell costs {2} less to cast if your life total is 5 or less.
// Exile target creature or planeswalker. Search its controller's graveyard, hand, and library for any number of cards with the same name as that permanent and exile them. That player shuffles, then draws a card for each card exiled from their hand this way.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THE_END, "The End", "{2}{B}{B}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::Not(Box::new(Condition::AmountAtLeast {
                amount: Amount::LifeOf(PlayerRef::Controller),
                n: 6,
            }))),
        })
        .spell(
            vec![TargetSpec::creature_or_planeswalker()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)),
                // Rule 701.23a: a search of three zones of that player; the
                // cards found are exiled and their library is shuffled.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(PlayerRef::ControllerOfTarget(0)),
                        CardSource::HandOf(PlayerRef::ControllerOfTarget(0)),
                        CardSource::LibraryOf(PlayerRef::ControllerOfTarget(0)),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).same_name_as_target(0),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
                Effect::DrawCards {
                    player: PlayerRef::ControllerOfTarget(0),
                    count: Amount::CountEvents {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Hand)
                            .to(FilterZone::Exile),
                        window: Window::ThisResolution,
                    },
                },
            ]),
        )
}
