use crate::helpers::*;
use crate::ids::UNHOLY_ANNEX_RITUAL_CHAMBER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Unholy Annex // Ritual Chamber
// Unholy Annex: At the beginning of your end step, draw a card. If you control a Demon, each opponent loses 2 life and you gain 2 life. Otherwise, you lose 2 life.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
// Ritual Chamber: When you unlock this door, create a 6/6 black Demon creature token with flying.
// (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the mana cost of a locked door to unlock it.)
pub fn card() -> CardDefinition {
    let id = UNHOLY_ANNEX_RITUAL_CHAMBER;
    CardDefinition::room(
        id.clone(),
        CardDefinition::enchantment(id.clone(), "Unholy Annex", "{2}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::your_end_step(),
                    vec![],
                    Effect::seq(vec![
                        Effect::draw(1),
                        Effect::if_else(
                            you_control_one(ObjectFilter::permanent().subtype("Demon").you_control()),
                            drain(2),
                            lose(2, PlayerRef::Controller),
                        ),
                    ]),
                )
                .with_text("At the beginning of your end step, draw a card. If you control a Demon, each opponent loses 2 life and you gain 2 life. Otherwise, you lose 2 life."),
            ),
        CardDefinition::enchantment(id, "Ritual Chamber", "{3}{B}{B}")
            .with_subtypes(&["Room"])
            .with_ability(
                Ability::triggered(
                    Trigger::unlocks_this_door(),
                    vec![],
                    Effect::create_tokens(token("dsk", token_ids::DEMON_6_6_BLACK_FLYING), 1),
                )
                .with_text("When you unlock this door, create a 6/6 black Demon creature token with flying."),
            ),
    )
}
