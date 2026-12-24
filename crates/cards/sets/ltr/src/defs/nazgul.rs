use crate::helpers::*;
use crate::ids::NAZGUL;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nazgûl: Deathtouch
// When this creature enters, the Ring tempts you.
// Whenever the Ring tempts you, put a +1/+1 counter on each Wraith you control.
// A deck can have up to nine cards named Nazgûl.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NAZGUL, "Nazgûl", "{2}{B}", &["Wraith", "Knight"], 1, 2)
        .with_keywords(&[Keyword::Deathtouch])
        .with_ability(
            Ability::when_enters(Effect::ring_tempts_you())
                .with_text("When this creature enters, the Ring tempts you."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::ring_tempts_you(),
                vec![],
                plus_one_counter_on(Objects::Matching(
                    ObjectFilter::permanent().subtype("Wraith").you_control(),
                )),
            )
            .with_text(
                "Whenever the Ring tempts you, put a +1/+1 counter on each Wraith you control.",
            ),
        )
}
