use crate::helpers::*;
use crate::ids::SPIRIT_SISTERS_CALL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, SharedQuality, TargetSpec};

// Spirit-Sister's Call: At the beginning of your end step, choose target permanent card in your graveyard. You may sacrifice a permanent that shares a card type with the chosen card. If you do, return the chosen card from your graveyard to the battlefield and it gains "If this permanent would leave the battlefield, exile it instead of putting it anywhere else."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SPIRIT_SISTERS_CALL, "Spirit-Sister's Call", "{3}{W}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![TargetSpec::object(
                    permanent_card(FilterZone::Graveyard).you_control(),
                )],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: ObjectFilter::permanent().you_control().shares(
                            SharedQuality::CardType,
                            ObjectFilter::in_zone(FilterZone::Any).with(Predicate::IsTarget(0)),
                        ),
                    },
                    then: Some(Box::new(Effect::seq(vec![
                        Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: false,
                            counters: vec![],
                        }
                        .named("entered"),
                        // Rule 614.1a, for as long as it stays there.
                        Effect::exile_instead_of_leaving(Objects::named("entered")),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("At the beginning of your end step, choose target permanent card in your graveyard. You may sacrifice a permanent that shares a card type with the chosen card. If you do, return the chosen card from your graveyard to the battlefield and it gains \"If this permanent would leave the battlefield, exile it instead of putting it anywhere else.\""),
        )
}
