use crate::ids::RETRIBUTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Retribution: Choose two target creatures controlled by the same opponent. That player chooses and sacrifices one of those creatures. Put a -1/-1 counter on the other.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RETRIBUTION, "Retribution", "{2}{R}{R}").spell(
        vec![
            TargetSpec::creature().opponent_controls(),
            TargetSpec::creature()
                .opponent_controls()
                .same_controller_as(0),
        ],
        Effect::seq(vec![
            // Rules 701.21a / 608.2b: the one player controlling any
            // sacrifices one of those still legal.
            Effect::PlayerSacrifices {
                player: PlayerRef::EachOpponent,
                filter: ObjectFilter::creature().among_targets(),
                count: Amount::Fixed(1),
            }
            .named("sacrificed"),
            // "The other": there's one only once one was sacrificed, and it
            // may be no creature without it (a God's devotion).
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::named("sacrificed"),
                    n: 1,
                },
                Effect::PutCounters {
                    on: Objects::Matching(ObjectFilter::permanent().among_targets()),
                    counter: CounterKind::MinusOneMinusOne,
                    count: Amount::Fixed(1),
                },
            ),
        ]),
    )
}
