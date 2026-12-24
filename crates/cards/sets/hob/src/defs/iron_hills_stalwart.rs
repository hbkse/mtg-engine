use crate::ids::IRON_HILLS_STALWART;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Iron Hills Stalwart: Reach, trample
// When this creature enters, attach target Equipment you control to up to one target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRON_HILLS_STALWART,
        "Iron Hills Stalwart",
        "{4}{R}",
        &["Dwarf", "Warrior"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Reach, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![
                TargetSpec::object(ObjectFilter::permanent().subtype("Equipment").you_control()),
                TargetSpec::creature()
                    .you_control()
                    .optional()
                    .separate_word(),
            ],
            Effect::Attach {
                what: Objects::Target(0),
                to: Objects::Target(1),
            },
        )
        .with_text("When this creature enters, attach target Equipment you control to up to one target creature you control."),
    )
}
