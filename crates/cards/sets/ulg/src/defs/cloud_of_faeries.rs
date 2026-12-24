use crate::ids::CLOUD_OF_FAERIES;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cloud of Faeries: Flying
// When this creature enters, untap up to two lands.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUD_OF_FAERIES,
        "Cloud of Faeries",
        "{1}{U}",
        &["Faerie"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::UntapUpTo {
                filter: ObjectFilter::permanent().with_type(CardType::Land),
                max: 2,
            },
        )
        .with_text("When this creature enters, untap up to two lands."),
    )
    .with_ability(Ability::cycling("{2}"))
}
