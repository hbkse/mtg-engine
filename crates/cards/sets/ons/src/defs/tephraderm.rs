use crate::ids::TEPHRADERM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Tephraderm: Whenever a creature deals damage to this creature, this creature deals that much damage to that creature.
// Whenever a spell deals damage to this creature, this creature deals that much damage to that spell's controller.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEPHRADERM, "Tephraderm", "{4}{R}", &["Beast"], 4, 5)
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .object(ObjectFilter::attached_self())
                        .source(ObjectFilter::creature()),
                ),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::That(That::TriggeringOther),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever a creature deals damage to this creature, this creature deals that much damage to that creature."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::DamageDealt)
                        .object(ObjectFilter::attached_self())
                        .source(ObjectFilter::spell()),
                ),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOf(That::TriggeringOther)),
                    amount: Amount::EventAmount,
                },
            )
            .with_text("Whenever a spell deals damage to this creature, this creature deals that much damage to that spell's controller."),
        )
}
