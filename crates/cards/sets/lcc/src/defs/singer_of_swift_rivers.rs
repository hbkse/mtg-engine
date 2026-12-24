use crate::helpers::*;
use crate::ids::SINGER_OF_SWIFT_RIVERS;
use mtg_engine_core::ability::{Ability, Keyword::Flash, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Singer of Swift Rivers: Flash
// When this creature enters, put a shield counter on another target creature you control. (If it would be dealt damage or destroyed, remove a shield counter from it instead.)
// You may cast Merfolk spells as though they had flash.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SINGER_OF_SWIFT_RIVERS,
        "Singer of Swift Rivers",
        "{1}{G}{U}",
        &["Merfolk", "Shaman"],
        3,
        2,
    )
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creatures_you_control().other())],
            put_counters(Objects::Target(0), CounterKind::shield(), 1),
        )
        .with_text(
            "When this creature enters, put a shield counter on another target creature you control.",
        ),
    )
    // Rule 702.8 / 609.4: an "as though" permission.
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell().subtype("Merfolk"),
    }))
}
