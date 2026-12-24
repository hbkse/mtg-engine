use crate::ids::CINDER_CLOUD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Cinder Cloud: Destroy target creature. If a white creature dies this way, Cinder Cloud deals damage to that creature's controller equal to the creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CINDER_CLOUD, "Cinder Cloud", "{3}{R}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::when(
                Condition::Happened {
                    event: EventFilter::dies(ObjectFilter::creature().color(Color::White)),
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
