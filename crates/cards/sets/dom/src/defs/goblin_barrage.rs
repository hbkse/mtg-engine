use crate::ids::GOBLIN_BARRAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Goblin Barrage: Kicker—Sacrifice an artifact or Goblin. (You may sacrifice an artifact or Goblin in addition to any other costs as you cast this spell.)
// Goblin Barrage deals 4 damage to target creature. If this spell was kicked, it also deals 4 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_BARRAGE, "Goblin Barrage", "{3}{R}")
        .with_ability(Ability::kicker_with(vec![Cost::SacrificeMatching(
            ObjectFilter::permanent().any_of(vec![
                ObjectFilter::permanent().with_type(CardType::Artifact),
                ObjectFilter::permanent().subtype("Goblin"),
            ]),
        )]))
        .spell(
            vec![
                TargetSpec::creature(),
                TargetSpec::player_or_planeswalker()
                    .if_kicked()
                    .separate_word(),
            ],
            Effect::seq(vec![
                Effect::damage(4, 0),
                Effect::when(
                    Condition::Kicked,
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(1),
                        amount: Amount::Fixed(4),
                    },
                ),
            ]),
        )
}
