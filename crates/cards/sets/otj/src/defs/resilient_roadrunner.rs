use crate::helpers::*;
use crate::ids::RESILIENT_ROADRUNNER;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Resilient Roadrunner: Haste, protection from Coyotes
// {3}: This creature can't be blocked this turn except by creatures with haste.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RESILIENT_ROADRUNNER,
        "Resilient Roadrunner",
        "{1}{R}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Haste])
    .with_ability(Ability::ProtectionFrom(
        ObjectFilter::in_zone(FilterZone::Any).subtype("Coyote"),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{3}")],
            vec![],
            // Rule 509.1b: a blocking restriction.
            Effect::restrict(
                Objects::This,
                Restriction::CantBeBlockedBy(ObjectFilter::creature().without_keyword(Haste)),
            ),
        )
        .with_text("{3}: This creature can't be blocked this turn except by creatures with haste."),
    )
}
