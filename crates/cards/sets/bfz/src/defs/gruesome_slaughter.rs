use crate::helpers::*;
use crate::ids::GRUESOME_SLAUGHTER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Gruesome Slaughter: Until end of turn, colorless creatures you control gain "{T}: This creature deals damage equal to its power to target creature."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRUESOME_SLAUGHTER, "Gruesome Slaughter", "{6}").spell(
        vec![],
        Effect::gain_ability(
            Objects::Matching(creatures_you_control().with(Predicate::ColorCount {
                min: None,
                max: Some(0),
            })),
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{T}: This creature deals damage equal to its power to target creature."),
        ),
    )
}
