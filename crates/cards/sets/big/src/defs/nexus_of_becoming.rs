use crate::helpers::*;
use crate::ids::NEXUS_OF_BECOMING;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter};
use mtg_engine_core::turn::Step;

// Nexus of Becoming: At the beginning of combat on your turn, draw a card. Then you may exile an artifact or creature card from your hand. If you do, create a token that's a copy of the exiled card, except it's a 3/3 Golem artifact creature in addition to its other types.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NEXUS_OF_BECOMING, "Nexus of Becoming", "{6}").with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .with_type(CardType::Artifact)
                        .with_type(CardType::Creature),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                }.named("taken"),
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::ZoneChange)
                            .from(FilterZone::Hand)
                            .to(FilterZone::Exile),
                        window: Window::ThisResolution,
                    },
                    token_copy(
                        Objects::named("taken"),
                        CopyExceptions {
                            power_toughness: Some((3, 3)),
                            add_types: vec![CardType::Artifact, CardType::Creature],
                            add_subtypes: vec!["Golem".to_string()],
                            ..Default::default()
                        },
                    ),
                ),
            ]),
        )
        .with_text("At the beginning of combat on your turn, draw a card. Then you may exile an artifact or creature card from your hand. If you do, create a token that's a copy of the exiled card, except it's a 3/3 Golem artifact creature in addition to its other types."),
    )
}
