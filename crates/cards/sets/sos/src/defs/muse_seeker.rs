use crate::helpers::*;
use crate::ids::MUSE_SEEKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Muse Seeker: Opus — Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless five or more mana was spent to cast that spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUSE_SEEKER, "Muse Seeker", "{1}{U}", &["Elf", "Wizard"], 1, 2)
        .with_ability(
            Ability::triggered(
                you_cast_instant_or_sorcery(),
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::when(
                        Condition::Not(Box::new(five_or_more_mana_spent(Objects::Triggering))),
                        discard(1),
                    ),
                ]),
            )
            .with_text("Opus — Whenever you cast an instant or sorcery spell, draw a card. Then discard a card unless five or more mana was spent to cast that spell."),
        )
}
