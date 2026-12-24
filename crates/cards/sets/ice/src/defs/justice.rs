use crate::helpers::*;
use crate::ids::JUSTICE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, ResolutionCost, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Justice: At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}.
// Whenever a red creature or spell deals damage, this enchantment deals that much damage to that creature's or spell's controller.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(JUSTICE, "Justice", "{2}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{W}{W}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
                },
            )
            .with_text("At the beginning of your upkeep, sacrifice this enchantment unless you pay {W}{W}."),
        )
        .with_ability(
            // Rule 120.4d: once per source for all the damage it dealt at
            // the same time.
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::SourceDealtDamage).source(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::creature().color(Color::Red),
                        ObjectFilter::spell().color(Color::Red),
                    ]),
                )),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever a red creature or spell deals damage, this enchantment deals that much damage to that creature's or spell's controller."),
        )
}
