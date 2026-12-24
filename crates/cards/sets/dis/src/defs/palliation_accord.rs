use crate::ids::PALLIATION_ACCORD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Palliation Accord: Whenever a creature an opponent controls becomes tapped, put a palliation counter on this enchantment.
// Remove a palliation counter from this enchantment: Prevent the next 1 damage that would be dealt to you this turn.
pub fn card() -> CardDefinition {
    let palliation = || CounterKind::Named("palliation".into());
    CardDefinition::enchantment(PALLIATION_ACCORD, "Palliation Accord", "{3}{W}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::becomes_tapped(ObjectFilter::creature().opponent_controls()),
                vec![],
                Effect::PutCounters {
                    on: Objects::This,
                    counter: palliation(),
                    count: Amount::Fixed(1),
                },
            )
            .with_text("Whenever a creature an opponent controls becomes tapped, put a palliation counter on this enchantment."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::RemoveCounters {
                    counter: palliation(),
                    count: 1,
                }],
                vec![],
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .next(Amount::Fixed(1))
                    .effect(),
            )
            .with_text("Remove a palliation counter from this enchantment: Prevent the next 1 damage that would be dealt to you this turn."),
        )
}
