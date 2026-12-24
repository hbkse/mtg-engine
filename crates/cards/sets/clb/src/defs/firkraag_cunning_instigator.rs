use crate::helpers::*;
use crate::ids::FIRKRAAG_CUNNING_INSTIGATOR;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{ControllerFilter, EventRole, FilterZone, ObjectFilter, TargetSpec};

// Firkraag, Cunning Instigator: Flying, haste
// Whenever one or more Dragons you control attack an opponent, goad target creature that player controls.
// Whenever a creature deals combat damage to one of your opponents, if that creature had to attack this combat, you put a +1/+1 counter on Firkraag and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FIRKRAAG_CUNNING_INSTIGATOR, "Firkraag, Cunning Instigator", "{3}{U}{R}", &["Dragon"], 3, 3)
        .legendary()
        .with_keywords(&[Keyword::Flying, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                // In a two-player game all of them attack the one opponent.
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::Attacked).object(
                        ObjectFilter::permanent()
                            .subtype("Dragon")
                            .you_control()
                            .attacking_player(ControllerFilter::Opponent),
                    ),
                ),
                vec![TargetSpec::object(opponents_creature())],
                Effect::goad(Objects::Target(0)),
            )
            .with_text("Whenever one or more Dragons you control attack an opponent, goad target creature that player controls."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::deals_damage(
                    ObjectFilter::creature(),
                    Some(true),
                    DamageRecipient::Player(Who::Opponent),
                ),
                // Rule 508.1d, as it was declared as an attacker.
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).events_during(
                        EventFilter::new(EventKind::Attacked).with(EventPredicate::HadToAttack),
                        EventRole::Object,
                        Window::ThisCombat,
                    ),
                },
                vec![],
                Effect::seq(vec![
                    plus_one_counter(Objects::This),
                    Effect::draw(1),
                ]),
            )
            .with_text("Whenever a creature deals combat damage to one of your opponents, if that creature had to attack this combat, you put a +1/+1 counter on Firkraag and you draw a card."),
        )
}
