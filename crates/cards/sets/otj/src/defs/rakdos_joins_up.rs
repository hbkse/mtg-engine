use crate::helpers::*;
use crate::ids::RAKDOS_JOINS_UP;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Rakdos Joins Up: When Rakdos Joins Up enters, return target creature card from your graveyard to the battlefield with two additional +1/+1 counters on it.
// Whenever a legendary creature you control dies, Rakdos Joins Up deals damage equal to that creature's power to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAKDOS_JOINS_UP, "Rakdos Joins Up", "{3}{B}{R}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::PutOntoBattlefield {
                    what: Objects::Target(0),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(2))],
                    under: None,
                    attached_to: None,
                },
            )
            .with_text("When Rakdos Joins Up enters, return target creature card from your graveyard to the battlefield with two additional +1/+1 counters on it."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().supertype(Supertype::Legendary)),
                vec![TargetSpec::opponent()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::Triggering,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("Whenever a legendary creature you control dies, Rakdos Joins Up deals damage equal to that creature's power to target opponent."),
        )
}
