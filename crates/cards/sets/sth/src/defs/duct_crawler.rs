use crate::helpers::*;
use crate::ids::DUCT_CRAWLER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Duct Crawler: {1}{R}: Target creature can't block this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUCT_CRAWLER, "Duct Crawler", "{R}", &["Insect"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{1}{R}")],
            vec![TargetSpec::creature()],
            // The filter is judged with Duct Crawler as "this" (the
            // resolving effect fills in its source).
            Effect::restrict(
                Objects::Target(0),
                Restriction::CantBlockCreatures(ObjectFilter::attached_self()),
            ),
        )
        .with_text("{1}{R}: Target creature can't block this creature this turn."),
    )
}
