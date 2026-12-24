use crate::helpers::*;
use crate::ids::UMARA_MYSTIC;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Umara Mystic: Flying
// Whenever you cast an instant, sorcery, or Wizard spell, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UMARA_MYSTIC,
        "Umara Mystic",
        "{1}{U}{R}",
        &["Merfolk", "Wizard"],
        1,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::casts(
                Who::You,
                ObjectFilter::spell().any_of(vec![
                    instant_or_sorcery_spell(),
                    ObjectFilter::spell().subtype("Wizard"),
                ]),
            ),
            vec![],
            Effect::pump_self(2, 0),
        )
        .with_text("Whenever you cast an instant, sorcery, or Wizard spell, this creature gets +2/+0 until end of turn."),
    )
}
