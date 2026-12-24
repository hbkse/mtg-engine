use crate::ids::CLOISTER_GARGOYLE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Cloister Gargoyle: When this creature enters, venture into the dungeon. (Enter the first room or advance to the next room.)
// As long as you've completed a dungeon, this creature gets +3/+0 and has flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOISTER_GARGOYLE,
        "Cloister Gargoyle",
        "{2}{W}",
        &["Gargoyle"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    // Rule 701.49.
    .with_ability(
        Ability::when_enters(Effect::venture())
            .with_text("When this creature enters, venture into the dungeon."),
    )
    // Rule 309.7.
    .with_ability(Ability::as_long_as(
        Condition::completed_dungeon(None),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(3),
            toughness: Amount::Fixed(0),
        },
    ))
    .with_ability(Ability::as_long_as(
        Condition::completed_dungeon(None),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Flying)),
        },
    ))
}
