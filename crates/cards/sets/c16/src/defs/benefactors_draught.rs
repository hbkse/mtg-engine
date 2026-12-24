use crate::helpers::*;
use crate::ids::BENEFACTORS_DRAUGHT;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::ObjectFilter;

// Benefactor's Draught: Untap all creatures. Until end of turn, whenever a creature an opponent controls blocks, draw a card.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BENEFACTORS_DRAUGHT, "Benefactor's Draught", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Untap(Objects::Matching(ObjectFilter::creature())),
            // Rule 603.7b: a delayed trigger with a stated duration.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::Blocks {
                    what: opponents_creatures(),
                    each_creature: false,
                    blocked: None,
                })),
                Effect::draw(1),
            ),
            Effect::draw(1),
        ]),
    )
}
