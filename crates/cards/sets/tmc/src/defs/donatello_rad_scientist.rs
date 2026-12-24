use crate::helpers::*;
use crate::ids::DONATELLO_RAD_SCIENTIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects};
use mtg_engine_core::target::TargetSpec;

// Donatello, Rad Scientist: Vigilance (Attacking doesn't cause this creature to tap.)
// When Donatello enters, tap up to three target creatures your opponents control. Put a stun counter on each of them. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(DONATELLO_RAD_SCIENTIST, "Donatello, Rad Scientist", "{5}{U}", &["Mutant", "Ninja", "Turtle"], 5, 6)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(opponents_creature()).up_to(Amount::Fixed(3))],
                tap_and_stun(Objects::EachTarget),
            )
            .with_text("When Donatello enters, tap up to three target creatures your opponents control. Put a stun counter on each of them."),
        )
}
