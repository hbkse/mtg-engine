use crate::helpers::*;
use crate::ids::PALINCHRON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Palinchron: Flying
// When this creature enters, untap up to seven lands.
// {2}{U}{U}: Return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PALINCHRON, "Palinchron", "{5}{U}{U}", &["Illusion"], 4, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::UntapUpTo {
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    max: 7,
                },
            )
            .with_text("When this creature enters, untap up to seven lands."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}{U}{U}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{2}{U}{U}: Return this creature to its owner's hand."),
        )
}
