use crate::ids::SCORCH_THE_FIELDS;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scorch the Fields: Destroy target land. Scorch the Fields deals 1 damage to each Human creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCORCH_THE_FIELDS, "Scorch the Fields", "{4}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::permanent().with_type(CardType::Land),
        )],
        Effect::seq(vec![
            Effect::Destroy(Objects::Target(0)),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(ObjectFilter::creature().subtype("Human")),
                amount: Amount::Fixed(1),
            },
        ]),
    )
}
