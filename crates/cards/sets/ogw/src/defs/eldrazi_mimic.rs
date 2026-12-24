use crate::ids::ELDRAZI_MIMIC;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Eldrazi Mimic: Whenever another colorless creature you control enters, you may have this creature's base power and toughness become equal to that creature's power and toughness until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELDRAZI_MIMIC, "Eldrazi Mimic", "{2}", &["Eldrazi"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::creature()
                        .with(Predicate::ColorCount {
                            min: None,
                            max: Some(0),
                        })
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::set_base_power_toughness(
                        Objects::This,
                        Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Power,
                        },
                        Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::Toughness,
                        },
                        true,
                    )),
                },
            )
            .with_text("Whenever another colorless creature you control enters, you may have this creature's base power and toughness become equal to that creature's power and toughness until end of turn."),
        )
}
