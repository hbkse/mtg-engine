use crate::helpers::*;
use crate::ids::SIX_SIDED_DIE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Six-Sided Die: Choose target creature. Roll a six-sided die.
// 1 — It has base toughness 1 until end of turn.
// 2 — Put two -1/-1 counters on it.
// 3 — Six-Sided Die deals 3 damage to it and you gain 3 life.
// 4 — It gets -4/-4 until end of turn.
// 5 — Destroy it.
// 6 — Exile it.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SIX_SIDED_DIE, "Six-Sided Die", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        // Rule 706.3a.
        Effect::roll_die(
            6,
            vec![
                (
                    1,
                    1,
                    Effect::SetBasePowerToughness {
                        what: Objects::Target(0),
                        power: None,
                        toughness: Some(Amount::Fixed(1)),
                        until_end_of_turn: true,
                    },
                ),
                (
                    2,
                    2,
                    put_counters(Objects::Target(0), CounterKind::MinusOneMinusOne, 2),
                ),
                (
                    3,
                    3,
                    Effect::seq(vec![
                        Effect::damage(3, DamageTo::Target(0)),
                        Effect::gain_life(3),
                    ]),
                ),
                (4, 4, Effect::pump(Objects::Target(0), -4, -4)),
                (5, 5, Effect::Destroy(Objects::Target(0))),
                (6, 6, Effect::exile(Objects::Target(0))),
            ],
        ),
    )
}
