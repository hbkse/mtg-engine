use crate::helpers::*;
use crate::ids::MANGARAS_EQUITY;
use mtg_engine_core::ability::{Ability, DamageRecipient, EnterChoiceKind, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, That};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Mangara's Equity: As this enchantment enters, choose black or red.
// At the beginning of your upkeep, sacrifice this enchantment unless you pay {1}{W}.
// Whenever a creature of the chosen color deals damage to you or a white creature you control, this enchantment deals that much damage to that creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MANGARAS_EQUITY, "Mangara's Equity", "{1}{W}{W}")
        .with_ability(Ability::as_enters_choose_among(
            EnterChoiceKind::Color,
            &["black", "red"],
        ))
        .with_ability(upkeep_sacrifice_unless_pay(
            "{1}{W}",
            "At the beginning of your upkeep, sacrifice this enchantment unless you pay {1}{W}.",
        ))
        .with_ability(
            Ability::triggered(
                Trigger::deals_damage(
                    ObjectFilter::creature().chosen_color(),
                    None,
                    DamageRecipient::Player(Who::You),
                ),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: That::Triggering.into(),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever a creature of the chosen color deals damage to you or a white creature you control, this enchantment deals that much damage to that creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::creature().chosen_color())
                        .object(ObjectFilter::creature().color(Color::White).you_control()),
                ),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: That::TriggeringOther.into(),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever a creature of the chosen color deals damage to you or a white creature you control, this enchantment deals that much damage to that creature."),
        )
}
