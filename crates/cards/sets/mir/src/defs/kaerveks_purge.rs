use crate::ids::KAERVEKS_PURGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Kaervek's Purge: Destroy target creature with mana value X. If that creature dies this way, Kaervek's Purge deals damage equal to the creature's power to the creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(KAERVEKS_PURGE, "Kaervek's Purge", "{X}{B}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().mana_value_amount(Amount::X),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::Happened {
                    event: EventFilter::dies(ObjectFilter::creature()),
                    window: Window::ThisResolution,
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::ControllerOfTarget(0)),
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ),
        ]),
    )
}
