use crate::ids::VIOLENT_ECHOES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Violent Echoes: Violent Echoes deals 6 damage to target creature or planeswalker. If excess damage was dealt to that permanent this way, empower Jace X, where X is that excess damage.
pub fn card() -> CardDefinition {
    CardDefinition::instant(VIOLENT_ECHOES, "Violent Echoes", "{2}{R}{R}").spell(
        vec![TargetSpec::creature_or_planeswalker()],
        Effect::seq(vec![
            Effect::damage(6, 0).named("damaged"),
            Effect::when(
                Condition::AmountAtLeast {
                    amount: Amount::excess_named("damaged"),
                    n: 1,
                },
                Effect::empower_jace_by(Amount::excess_named("damaged")),
            ),
        ]),
    )
}
