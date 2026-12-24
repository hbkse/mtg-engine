use crate::ids::OBSTINATE_FAMILIAR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Obstinate Familiar: If you would draw a card, you may skip that draw instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OBSTINATE_FAMILIAR,
        "Obstinate Familiar",
        "{R}",
        &["Lizard"],
        1,
        1,
    )
    // Rule 614.10: skipping a draw replaces it with nothing.
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Draw {
            who: Who::You,
            condition: None,
            already_drawn: 0,
        },
        instead: Instead::Optional(Box::new(Instead::Effect(Box::new(Effect::seq(vec![]))))),
    }))
}
