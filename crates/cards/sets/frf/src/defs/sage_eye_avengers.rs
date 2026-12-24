use crate::ids::SAGE_EYE_AVENGERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sage-Eye Avengers: Prowess (Whenever you cast a noncreature spell, this creature gets +1/+1 until end of turn.)
// Whenever this creature attacks, you may return target creature to its owner's hand if its power is less than this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAGE_EYE_AVENGERS, "Sage-Eye Avengers", "{4}{U}{U}", &["Djinn", "Monk"], 4, 5)

    .with_ability(Ability::prowess())
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().max_power_amount(Amount::Plus(
                            Box::new(Amount::Quantity { of: Objects::This, what: Quantity::Power }),
                            -1,
                        )),
                    },
                    Effect::ReturnToHand(Objects::Target(0)),
                )),
            },
        )
        .with_text("Whenever this creature attacks, you may return target creature to its owner's hand if its power is less than this creature's power."),
    )
}
