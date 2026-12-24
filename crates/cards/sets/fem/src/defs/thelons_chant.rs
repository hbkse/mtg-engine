use crate::helpers::*;
use crate::ids::THELONS_CHANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Thelon's Chant: At the beginning of your upkeep, sacrifice this enchantment unless you pay {G}.
// Whenever a player puts a Swamp onto the battlefield, this enchantment deals 3 damage to that player unless the player puts a -1/-1 counter on a creature they control.
pub fn card() -> CardDefinition {
    let their_creature = || ObjectFilter::creature().triggering_player_controls();
    let counter = ResolutionCost::Perform {
        effect: Box::new(Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Triggering, their_creature(), 1).named("chosen"),
            put_counters(Objects::named("chosen"), CounterKind::MinusOneMinusOne, 1),
        ])),
        payable: Some(Condition::AmountAtLeast {
            amount: count(their_creature()),
            n: 1,
        }),
    };
    CardDefinition::enchantment(THELONS_CHANT, "Thelon's Chant", "{1}{G}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{G}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this enchantment unless you pay {G}."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::puts_onto_battlefield(
                    Who::Any,
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .subtype("Swamp"),
                )),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: counter,
                    then: None,
                    otherwise: Some(Box::new(Effect::damage(3, PlayerRef::Triggering))),
                },
            )
            .with_text("Whenever a player puts a Swamp onto the battlefield, this enchantment deals 3 damage to that player unless the player puts a -1/-1 counter on a creature they control."),
        )
}
