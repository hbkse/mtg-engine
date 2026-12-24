use crate::ids::PHYREXIAN_SLAYER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Slayer: Flying
// Whenever this creature becomes blocked by a white creature, destroy that creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PHYREXIAN_SLAYER, "Phyrexian Slayer", "{3}{B}", &["Phyrexian", "Minion"], 2, 2)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        // Rule 509.3d.
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: ObjectFilter::attached_self(),
                each_creature: true,
                by: Some(ObjectFilter::creature().color(Color::White)),
            },
            vec![],
            Effect::destroy_no_regeneration(Objects::Triggering),
        )
        .with_text("Whenever this creature becomes blocked by a white creature, destroy that creature. It can't be regenerated."),
    )
}
