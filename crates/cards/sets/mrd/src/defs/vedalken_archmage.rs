use crate::ids::VEDALKEN_ARCHMAGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType::Artifact;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Vedalken Archmage: Whenever you cast an artifact spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEDALKEN_ARCHMAGE,
        "Vedalken Archmage",
        "{2}{U}{U}",
        &["Vedalken", "Wizard"],
        0,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(Artifact)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast an artifact spell, draw a card."),
    )
}
