use crate::helpers::*;
use crate::ids::SPELLSTUTTER_SPRITE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Spellstutter Sprite: Flash
// Flying
// When this creature enters, counter target spell with mana value X or less, where X is the number of Faeries you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPELLSTUTTER_SPRITE,
        "Spellstutter Sprite",
        "{1}{U}",
        &["Faerie", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flash, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rules 601.2c / 608.2b: X is counted when targeting and again
            // as it resolves.
            vec![TargetSpec::object(ObjectFilter::spell().max_mana_value_amount(
                count(ObjectFilter::permanent().subtype("Faerie").you_control()),
            ))],
            Effect::counter(0),
        )
        .with_text("When this creature enters, counter target spell with mana value X or less, where X is the number of Faeries you control."),
    )
}
