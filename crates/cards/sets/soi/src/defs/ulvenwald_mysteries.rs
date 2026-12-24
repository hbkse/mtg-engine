use crate::helpers::*;
use crate::ids::ULVENWALD_MYSTERIES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Ulvenwald Mysteries: Whenever a nontoken creature you control dies, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a Clue, create a 1/1 white Human Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ULVENWALD_MYSTERIES, "Ulvenwald Mysteries", "{2}{G}")
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control().token(false)),
                vec![],
                Effect::investigate(),
            )
            .with_text("Whenever a nontoken creature you control dies, investigate."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
                ),
                vec![],
                Effect::create_tokens(token("soi", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
            )
            .with_text(
                "Whenever you sacrifice a Clue, create a 1/1 white Human Soldier creature token.",
            ),
        )
}
