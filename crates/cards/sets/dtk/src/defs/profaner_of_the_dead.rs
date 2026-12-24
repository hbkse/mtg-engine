use crate::ids::PROFANER_OF_THE_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Profaner of the Dead: Exploit (When this creature enters, you may sacrifice a creature.)
// When this creature exploits a creature, return to their owners' hands all creatures your opponents control with toughness less than the exploited creature's toughness.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PROFANER_OF_THE_DEAD, "Profaner of the Dead", "{3}{U}", &["Snake", "Wizard"], 3, 3)
        .with_ability(Ability::exploit())
        .with_ability(
            Ability::triggered(
                Trigger::exploits(ObjectFilter::creature()),
                vec![],
                // Rule 702.110b: the exploited creature is judged as it
                // last existed (608.2h).
                Effect::ReturnToHand(Objects::Matching(
                    ObjectFilter::creature()
                        .opponent_controls()
                        .max_toughness_amount(Amount::Minus(
                            Box::new(Amount::Quantity {
                                of: Objects::TriggeringOther,
                                what: Quantity::Toughness,
                            }),
                            Box::new(Amount::Fixed(1)),
                        )),
                )),
            )
            .with_text("When this creature exploits a creature, return to their owners' hands all creatures your opponents control with toughness less than the exploited creature's toughness."),
        )
}
