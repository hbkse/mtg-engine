use crate::ids::OWLIN_SPIRALMANCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Owlin Spiralmancer: Flying, vigilance
// Whenever you cast your first spell with {X} in its mana cost each turn, you may copy it. You may choose new targets for the copy. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(OWLIN_SPIRALMANCER, "Owlin Spiralmancer", "{3}{U}", &["Bird", "Wizard"], 3, 4)
        .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
        .with_ability(
            Ability::triggered(
                // Those cast before it was on the battlefield count too (ruling).
                Trigger::On(
                    EventFilter::cast(Who::You, ObjectFilter::spell().x_in_mana_cost()).nth(1),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                },
            )
            .with_text("Whenever you cast your first spell with {X} in its mana cost each turn, you may copy it. You may choose new targets for the copy."),
        )
}
