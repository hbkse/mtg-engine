use crate::ids::RAUBAHN_BULL_OF_ALA_MHIGO;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raubahn, Bull of Ala Mhigo: Ward—Pay life equal to Raubahn's power.
// Whenever Raubahn attacks, attach up to one target Equipment you control to target attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAUBAHN_BULL_OF_ALA_MHIGO,
        "Raubahn, Bull of Ala Mhigo",
        "{1}{R}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_ability(Ability::ward_with(
        ResolutionCost::Life {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
        "Pay life equal to Raubahn's power.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control())
                    .optional(),
                TargetSpec::object(ObjectFilter::creature().attacking()).separate_word(),
            ],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::Target(1),
            },
        )
        .with_text("Whenever Raubahn attacks, attach up to one target Equipment you control to target attacking creature."),
    )
}
