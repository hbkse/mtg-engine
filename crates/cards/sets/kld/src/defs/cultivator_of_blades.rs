use crate::ids::CULTIVATOR_OF_BLADES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Cultivator of Blades: Fabricate 2 (When this creature enters, put two +1/+1 counters on it or create two 1/1 colorless Servo artifact creature tokens.)
// Whenever this creature attacks, you may have other attacking creatures get +X/+X until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CULTIVATOR_OF_BLADES, "Cultivator of Blades", "{3}{G}{G}", &["Elf", "Artificer"], 1, 1)
        .with_ability(Ability::fabricate(2))
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Rule 608.2h: X is its power as the ability resolves.
                Effect::Optional {
                    effect: Box::new(Effect::Pump {
                        what: Objects::Matching(ObjectFilter::creature().attacking().other()),
                        power: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                        toughness: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    }),
                },
            )
            .with_text("Whenever this creature attacks, you may have other attacking creatures get +X/+X until end of turn, where X is this creature's power."),
        )
}
