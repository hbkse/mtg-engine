use crate::helpers::*;
use crate::ids::THE_FIFTH_DOCTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::Predicate;

// The Fifth Doctor: Peaceful Coexistence — At the beginning of your end step, put a +1/+1 counter on each creature you control that didn't attack or enter this turn. Untap those creatures.
pub fn card() -> CardDefinition {
    let those = || Objects::named("those");
    CardDefinition::creature(THE_FIFTH_DOCTOR, "The Fifth Doctor", "{2}{W}{U}", &["Time Lord", "Doctor"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::seq(vec![
                    Effect::call(
                        "those",
                        Objects::Matching(
                            creatures_you_control()
                                .with(!Predicate::AttackedThisTurn)
                                .with(!Predicate::EnteredZoneThisTurn),
                        ),
                    ),
                    plus_one(those(), 1),
                    Effect::Untap(those()),
                ]),
            )
            .with_text("Peaceful Coexistence — At the beginning of your end step, put a +1/+1 counter on each creature you control that didn't attack or enter this turn. Untap those creatures."),
        )
}
