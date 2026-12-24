use crate::helpers::*;
use crate::ids::JUSTICE_VANCE_ASTROVIK;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, TargetSpec};

// Justice, Vance Astrovik: Flying
// When Justice enters, return up to one target nonland, nontoken permanent to its owner's hand.
// Whenever another nonland permanent you control is returned to its owner's hand, put a +1/+1 counter on Justice.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUSTICE_VANCE_ASTROVIK,
        "Justice, Vance Astrovik",
        "{2}{U}",
        &["Mutant", "Hero"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(nonland_permanent().token(false)).optional()],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Justice enters, return up to one target nonland, nontoken permanent to its owner's hand."),
    )
    .with_ability(
        Ability::triggered(
            // Judged as it last existed on the battlefield (rule 603.10a).
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .object(nonland_permanent().you_control().other())
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Hand),
            ),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Whenever another nonland permanent you control is returned to its owner's hand, put a +1/+1 counter on Justice."),
    )
}
