use crate::helpers::*;
use crate::ids::SCAVENGERS_TALENT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scavenger's Talent: (Gain the next level as a sorcery to add its ability.)
// Whenever one or more creatures you control die, create a Food token. This ability triggers only once each turn.
// {1}{B}: Level 2
// Whenever you sacrifice a permanent, target player mills two cards.
// {2}{B}: Level 3
// At the beginning of your end step, you may sacrifice three other nonland permanents. If you do, return a creature card from your graveyard to the battlefield with a finality counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::class(SCAVENGERS_TALENT, "Scavenger's Talent", "{B}")
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::OneOrMore(EventFilter::dies(creatures_you_control())),
                vec![],
                create_food(),
            )
            .with_text("Whenever one or more creatures you control die, create a Food token. This ability triggers only once each turn."),
        )
        .class_level(
            2,
            "{1}{B}",
            vec![
                Ability::triggered(
                    Trigger::On(
                        EventFilter::new(EventKind::Sacrificed)
                            .object(ObjectFilter::permanent())
                            .by(Who::You),
                    ),
                    vec![TargetSpec::player()],
                    Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(2),
                    },
                )
                .with_text("Whenever you sacrifice a permanent, target player mills two cards."),
            ],
        )
        .class_level(
            3,
            "{2}{B}",
            vec![
                Ability::triggered(
                    Trigger::your_end_step(),
                    vec![],
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::SacrificeSeveral {
                            filter: nonland_permanent().you_control().other(),
                            count: 3,
                        },
                        then: Some(Box::new(Effect::seq(vec![
                            Effect::choose_objects(
                                PlayerRef::Controller,
                                creature_card_in_your_graveyard(),
                                1,
                            ).named("chosen"),
                            Effect::PutOntoBattlefield {
                                what: Objects::named("chosen"),
                                owner_controls: false,
                                under: None,
                                attached_to: None,
                                tapped: false,
                                counters: vec![(CounterKind::finality(), Amount::Fixed(1))],
                            },
                        ]))),
                        otherwise: None,
                    },
                )
                .with_text("At the beginning of your end step, you may sacrifice three other nonland permanents. If you do, return a creature card from your graveyard to the battlefield with a finality counter on it."),
            ],
        )
}
