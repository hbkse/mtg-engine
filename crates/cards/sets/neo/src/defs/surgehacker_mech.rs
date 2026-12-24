use crate::helpers::*;
use crate::ids::SURGEHACKER_MECH;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Surgehacker Mech: Menace
// When this Vehicle enters, it deals damage equal to twice the number of Vehicles you control to target creature or planeswalker an opponent controls.
// Crew 4
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SURGEHACKER_MECH, "Surgehacker Mech", "{4}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .with_type(CardType::Planeswalker)
                        .opponent_controls(),
                )],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Scaled(
                        Box::new(count(ObjectFilter::permanent().subtype("Vehicle").you_control())),
                        2,
                    ),
                },
            )
            .with_text("When this Vehicle enters, it deals damage equal to twice the number of Vehicles you control to target creature or planeswalker an opponent controls."),
        )
        .with_ability(Ability::crew(4))
}
