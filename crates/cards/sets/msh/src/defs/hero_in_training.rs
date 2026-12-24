use crate::helpers::*;
use crate::ids::HERO_IN_TRAINING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hero in Training: When this creature enters, draw a card. If you control another Hero, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HERO_IN_TRAINING,
        "Hero in Training",
        "{2}{W}",
        &["Human", "Hero"],
        2,
        2,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::draw(1),
            Effect::when(
                control_at_least(ObjectFilter::permanent().subtype("Hero").other(), 1),
                Effect::gain_life(2),
            ),
        ]))
        .with_text(
            "When this creature enters, draw a card. If you control another Hero, you gain 2 life.",
        ),
    )
}
