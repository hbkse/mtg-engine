use crate::ids::SULFUROUS_BLAST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Sulfurous Blast: Sulfurous Blast deals 2 damage to each creature and each player. If you cast this spell during your main phase, Sulfurous Blast deals 3 damage to each creature and each player instead.
pub fn card() -> CardDefinition {
    let deal = |n: i32| Effect::DealDamage {
        from: Objects::This,
        to: DamageTo::Several(vec![
            DamageTo::Each(ObjectFilter::creature()),
            DamageTo::Players(PlayerRef::EachPlayer),
        ]),
        amount: Amount::Fixed(n),
    };
    CardDefinition::instant(SULFUROUS_BLAST, "Sulfurous Blast", "{2}{R}{R}").spell(
        vec![],
        // Rule 601.2: judged as it was cast.
        Effect::if_else(
            Condition::WhenCast(Box::new(Condition::All(vec![
                Condition::YourTurn,
                Condition::Any(vec![
                    Condition::DuringStep(Step::PrecombatMain),
                    Condition::DuringStep(Step::PostcombatMain),
                ]),
            ]))),
            deal(3),
            deal(2),
        ),
    )
}
