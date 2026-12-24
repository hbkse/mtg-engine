use crate::ids::SPIDER_MAN_HOMETOWN_HERO;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spider-Man, Hometown Hero: Reach
// When Spider-Man enters, target creature with power 2 or less can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_HOMETOWN_HERO,
        "Spider-Man, Hometown Hero",
        "{4}{R}",
        &["Spider", "Human", "Hero"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
        )
        .with_text("When Spider-Man enters, target creature with power 2 or less can't be blocked this turn."),
    )
}
