use crate::helpers::*;
use crate::ids::LAVABALL_TRAP;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lavaball Trap: If an opponent had two or more lands enter the battlefield under their control this turn, you may pay {3}{R}{R} rather than pay this spell's mana cost.
// Destroy two target lands. Lavaball Trap deals 4 damage to each creature.
pub fn card() -> CardDefinition {
    let land = || TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land));
    CardDefinition::instant(LAVABALL_TRAP, "Lavaball Trap", "{6}{R}{R}")
        .with_subtypes(&["Trap"])
        .with_ability(Ability::AlternativeCost {
            cost: cost("{3}{R}{R}"),
            condition: Some(Condition::AmountAtLeast {
                amount: Amount::count_this_turn(EventFilter::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .opponent_controls(),
                )),
                n: 2,
            }),
            additional: vec![],
            spend_only_mana_from: None,
        })
        .spell(
            vec![land(), land()],
            Effect::seq(vec![
                Effect::Destroy(Objects::EachTarget),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Each(ObjectFilter::creature()),
                    amount: Amount::Fixed(4),
                },
            ]),
        )
}
