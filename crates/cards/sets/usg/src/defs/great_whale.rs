use crate::ids::GREAT_WHALE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Great Whale: When this creature enters, untap up to seven lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREAT_WHALE, "Great Whale", "{5}{U}{U}", &["Whale"], 5, 5)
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
}
