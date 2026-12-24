use crate::ids::DESPERATE_GAMBIT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Desperate Gambit: Choose a source you control and flip a coin. If you win the flip, the next time that source would deal damage this turn, it deals double that damage instead. If you lose the flip, the next time it would deal damage this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DESPERATE_GAMBIT, "Desperate Gambit", "{R}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 609.7a: what a source of damage may be.
            Effect::choose_objects(
                PlayerRef::Controller,
                ObjectFilter::in_zone(FilterZone::Any)
                    .with(Predicate::LastControlledBy(ControllerFilter::You))
                    .with(Predicate::ChoosableDamageSource),
                1,
            )
            .named("chosen"),
            Effect::flip_coin(
                Some(
                    DamageShield::dealt_by(Objects::named("chosen"))
                        .next_time()
                        .double()
                        .effect(),
                ),
                Some(
                    DamageShield::dealt_by(Objects::named("chosen"))
                        .next_time()
                        .effect(),
                ),
            ),
        ]),
    )
}
