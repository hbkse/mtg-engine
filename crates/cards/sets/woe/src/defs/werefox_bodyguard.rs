use crate::helpers::*;
use crate::ids::WEREFOX_BODYGUARD;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Werefox Bodyguard: Flash
// When this creature enters, exile up to one other target non-Fox creature until this creature leaves the battlefield.
// {1}{W}, Sacrifice this creature: You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEREFOX_BODYGUARD,
        "Werefox Bodyguard",
        "{1}{W}{W}",
        &["Elf", "Fox", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        // Rule 610.3.
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().other().not_subtype("Fox"),
            )
            .optional()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile up to one other target non-Fox creature until this creature leaves the battlefield."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::gain_life(2),
        )
        .with_text("{1}{W}, Sacrifice this creature: You gain 2 life."),
    )
}
