use crate::ids::PHYREXIAN_REAPER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Reaper: Whenever this creature becomes blocked by a green creature, destroy that creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHYREXIAN_REAPER, "Phyrexian Reaper", "{4}{B}", &["Phyrexian", "Zombie"], 3, 3)
    .with_ability(
        // Rule 509.3d.
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: Some(ObjectFilter::creature().color(Color::Green)),
            },
            vec![],
            Effect::destroy_no_regeneration(Objects::Triggering),
        )
        .with_text("Whenever this creature becomes blocked by a green creature, destroy that creature. It can't be regenerated."),
    )
}
