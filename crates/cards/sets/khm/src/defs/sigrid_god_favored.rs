use crate::ids::SIGRID_GOD_FAVORED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sigrid, God-Favored: Flash
// First strike, protection from God creatures
// When Sigrid enters, exile up to one target attacking or blocking creature until Sigrid leaves the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SIGRID_GOD_FAVORED,
        "Sigrid, God-Favored",
        "{1}{W}{W}",
        &["Human", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash, Keyword::FirstStrike])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any)
            .with_type(mtg_engine_core::card::CardType::Creature)
            .subtype("God"),
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().in_combat()).optional()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When Sigrid enters, exile up to one target attacking or blocking creature until Sigrid leaves the battlefield."),
    )
}
