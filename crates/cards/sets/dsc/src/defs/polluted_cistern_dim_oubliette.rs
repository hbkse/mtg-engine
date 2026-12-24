use crate::helpers::*;
use crate::ids::POLLUTED_CISTERN_DIM_OUBLIETTE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Polluted Cistern // Dim Oubliette
// Polluted Cistern: Whenever one or more cards are put into your graveyard from your library, each opponent loses 1 life for each card type among those cards.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Dim Oubliette: When you unlock this door, mill three cards, then return a creature card from your graveyard to the battlefield.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = POLLUTED_CISTERN_DIM_OUBLIETTE;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Polluted Cistern", "{1}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::OneOrMore(
                        EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Library)
                            .to(FilterZone::Graveyard)
                            .object(ObjectFilter::in_zone(FilterZone::Any).you_own()),
                    ),
                    vec![],
                    Effect::LoseLife {
                        player: PlayerRef::EachOpponent,
                        amount: Amount::Aggregate {
                            over: Objects::named("them"),
                            what: Aggregate::DistinctCardTypes,
                        },
                    },
                )
                .with_text("Whenever one or more cards are put into your graveyard from your library, each opponent loses 1 life for each card type among those cards."),
            ),
        CardDefinition::enchantment(id, "Dim Oubliette", "{4}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::seq(vec![
                        Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(3),
                        },
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::Graveyard,
                            filter: creature_card_in_your_graveyard(),
                            min: 1,
                            max: 1,
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ]),
                )
                .with_text("When you unlock this door, mill three cards, then return a creature card from your graveyard to the battlefield."),
            ),
    )
}
