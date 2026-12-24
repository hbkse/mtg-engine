use crate::ids::TUNDRA_FUMAROLE;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tundra Fumarole: Tundra Fumarole deals 4 damage to target creature or planeswalker. Add {C} for each {S} spent to cast this spell. Until end of turn, you don't lose this mana as steps and phases end. ({S} is mana from a snow source.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TUNDRA_FUMAROLE, "Tundra Fumarole", "{1}{R}{R}")
        .with_supertype(Supertype::Snow)
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Planeswalker]),
            )],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(4),
                },
                // Rules 107.4h / 106.4: persistent colorless mana.
                Effect::ProduceMana {
                    mana: ManaProduce::ChoiceCounted {
                        options: vec![ManaType::Colorless],
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::SnowManaSpentToCast,
                        },
                    },
                    restriction: None,
                    rider: None,
                    persistent: true,
                },
            ]),
        )
}
