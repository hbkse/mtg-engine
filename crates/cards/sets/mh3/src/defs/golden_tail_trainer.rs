use crate::helpers::creatures_you_control;
use crate::ids::GOLDEN_TAIL_TRAINER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Golden-Tail Trainer: Aura and Equipment spells you cast cost {X} less to cast, where X is this creature's power.
// Whenever this creature attacks, other modified creatures you control get +X/+X until end of turn, where X is this creature's power. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    let x = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(GOLDEN_TAIL_TRAINER, "Golden-Tail Trainer", "{1}{G}{W}", &["Fox", "Samurai"], 1, 3)
        // Rule 118.7a.
        .with_ability(Ability::Static(StaticAbility::CostReductionBy {
            spells: ObjectFilter::spell()
                .you_control()
                .subtype("Aura")
                .subtype("Equipment"),
            amount: x(),
        }))
        .with_ability(
            Ability::when_attacks(Effect::Pump {
                // Rule 700.9: modified.
                what: Objects::Matching(creatures_you_control().modified(true).other()),
                power: x(),
                toughness: x(),
            })
            .with_text("Whenever this creature attacks, other modified creatures you control get +X/+X until end of turn, where X is this creature's power."),
        )
}
