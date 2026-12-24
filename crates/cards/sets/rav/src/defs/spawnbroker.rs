use crate::ids::SPAWNBROKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spawnbroker: When this creature enters, you may exchange control of target creature you control and target creature with power less than or equal to that creature's power an opponent controls.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPAWNBROKER, "Spawnbroker", "{2}{U}", &["Human", "Wizard"], 1, 1)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::object(
                        ObjectFilter::creature()
                            .opponent_controls()
                            .max_power_amount(Amount::Quantity {
                                of: Objects::Target(0),
                                what: Quantity::Power,
                            }),
                    ),
                ],
                Effect::Optional {
                    effect: Box::new(Effect::ExchangeControl {
                        a: Objects::Target(0),
                        b: Objects::Target(1),
                    }),
                },
            )
            .with_text("When this creature enters, you may exchange control of target creature you control and target creature with power less than or equal to that creature's power an opponent controls."),
        )
}
