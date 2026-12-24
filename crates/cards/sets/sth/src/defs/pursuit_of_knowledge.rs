use crate::helpers::*;
use crate::ids::PURSUIT_OF_KNOWLEDGE;
use mtg_engine_core::ability::{Ability, Cost, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Pursuit of Knowledge: If you would draw a card, you may put a study counter on this enchantment instead.
// Remove three study counters from this enchantment, Sacrifice this enchantment: Draw seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PURSUIT_OF_KNOWLEDGE, "Pursuit of Knowledge", "{3}{W}")
        // Rule 614.1a: an optional replacement.
        .with_ability(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Optional(Box::new(Instead::Effect(Box::new(put_counters(
                Objects::This,
                named("study"),
                1,
            ))))),
        }))
        .with_ability(
            Ability::activated(
                vec![
                    Cost::RemoveCounters {
                        counter: named("study"),
                        count: 3,
                    },
                    Cost::SacrificeThis,
                ],
                vec![],
                Effect::draw(7),
            )
            .with_text("Remove three study counters from this enchantment, Sacrifice this enchantment: Draw seven cards."),
        )
}
