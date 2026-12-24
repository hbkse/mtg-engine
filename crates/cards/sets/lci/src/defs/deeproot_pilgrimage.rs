use crate::helpers::*;
use crate::ids::DEEPROOT_PILGRIMAGE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::ObjectFilter;

// Deeproot Pilgrimage: Whenever one or more nontoken Merfolk you control become tapped, create a 1/1 blue Merfolk creature token with hexproof.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEEPROOT_PILGRIMAGE, "Deeproot Pilgrimage", "{1}{U}")
        .with_ability(
            // Rule 603.2c: once for Merfolk that become tapped together.
            Ability::triggered(
                Trigger::OneOrMore(EventFilter::new(EventKind::Tapped).object(
                    ObjectFilter::permanent()
                        .subtype("Merfolk")
                        .you_control()
                        .token(false),
                )),
                vec![],
                Effect::create_tokens(token("lci", token_ids::MERFOLK_1_1_BLUE_HEXPROOF), 1),
            )
            .with_text("Whenever one or more nontoken Merfolk you control become tapped, create a 1/1 blue Merfolk creature token with hexproof."),
        )
}
