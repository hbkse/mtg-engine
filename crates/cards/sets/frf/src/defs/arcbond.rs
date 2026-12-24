use crate::ids::ARCBOND;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::*;

// Arcbond: Choose target creature. Whenever that creature is dealt damage this turn, it deals that much damage to each other creature and each player.
pub fn card() -> CardDefinition {
    // "That creature" is fixed as the delayed trigger is created (603.7c).
    let that_creature = || ObjectFilter::creature().with(Predicate::IsTarget(0));
    CardDefinition::instant(ARCBOND, "Arcbond", "{2}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::delayed(
            DelayedAt::WheneverThisTurn(Box::new(Trigger::dealt_damage(that_creature()))),
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::Matching(that_creature()),
                    to: DamageTo::Each(
                        ObjectFilter::creature()
                            .with(Predicate::Not(Box::new(Predicate::IsTarget(0)))),
                    ),
                    amount: Amount::EventAmount,
                },
                Effect::DealDamage {
                    from: Objects::Matching(that_creature()),
                    to: DamageTo::Players(PlayerRef::EachPlayer),
                    amount: Amount::EventAmount,
                },
            ]),
        ),
    )
}
