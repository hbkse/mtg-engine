use crate::ids::PEREGRINE_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Peregrine Drake: Flying
// When this creature enters, untap up to five lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PEREGRINE_DRAKE,
        "Peregrine Drake",
        "{4}{U}",
        &["Drake"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                max: 5,
            },
        )
        .with_text("When this creature enters, untap up to five lands."),
    )
}
