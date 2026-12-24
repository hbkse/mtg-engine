use crate::ids::TIDE_SKIMMER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tide Skimmer: Flying
// Whenever you attack with two or more creatures with flying, draw a card.
// Rules 508.1 / 603.2: once for the declaration, counting the attackers
// with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TIDE_SKIMMER, "Tide Skimmer", "{3}{U}", &["Drake"], 2, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::triggered(
                Trigger::attack_with(Who::You, ObjectFilter::creature().with_keyword(Flying), 2),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever you attack with two or more creatures with flying, draw a card."),
        )
}
