use crate::ids::PRIDE_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Pride Guardian: Defender
// Whenever this creature blocks, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PRIDE_GUARDIAN,
        "Pride Guardian",
        "{W}",
        &["Cat", "Monk"],
        0,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::gain_life(3),
        )
        .with_text("Whenever this creature blocks, you gain 3 life."),
    )
}
