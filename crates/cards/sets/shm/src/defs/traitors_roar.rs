use crate::ids::TRAITORS_ROAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Traitor's Roar: Tap target untapped creature. It deals damage equal to its power to its controller.
// Conspire (As you cast this spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose a new target for the copy.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAITORS_ROAR, "Traitor's Roar", "{4}{B/R}")
        .with_ability(Ability::conspire())
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().tapped(false))],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                Effect::DealDamage {
                    from: Objects::Target(0),
                    to: DamageTo::ItsController,
                    amount: Amount::Quantity {
                        of: Objects::Target(0),
                        what: Quantity::Power,
                    },
                },
            ]),
        )
}
