use crate::ids::SUMMON_PRIMAL_GARUDA;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Summon: Primal Garuda: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Aerial Blast — This creature deals 4 damage to target tapped creature an opponent controls.
// II, III — Slipstream — Another target creature you control gets +1/+0 and gains flying until end of turn.
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::saga(SUMMON_PRIMAL_GARUDA, "Summon: Primal Garuda", "{3}{W}")
        .also_type(CardType::Creature)
        .with_subtypes(&["Saga", "Harpy"])
        .with_pt(3, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::chapter(
                &[1],
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls().tapped(true),
                )],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(4),
                },
            )
            .with_text("I — Aerial Blast — This creature deals 4 damage to target tapped creature an opponent controls."),
        )
        .with_ability(
            Ability::chapter(
                &[2, 3],
                vec![TargetSpec::creature().you_control().other()],
                Effect::seq(vec![
                    Effect::pump(0, 1, 0),
                    Effect::gain_keyword(Objects::Target(0), Flying),
                ]),
            )
            .with_text("II, III — Slipstream — Another target creature you control gets +1/+0 and gains flying until end of turn."),
        )
}
