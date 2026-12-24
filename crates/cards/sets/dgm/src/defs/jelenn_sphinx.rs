use crate::ids::JELENN_SPHINX;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Jelenn Sphinx: Flying, vigilance
// Whenever this creature attacks, other attacking creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(JELENN_SPHINX, "Jelenn Sphinx", "{3}{W}{U}", &["Sphinx"], 1, 5).with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().attacking().other()),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            )
            .with_text("Whenever this creature attacks, other attacking creatures get +1/+1 until end of turn."),
        )
}
