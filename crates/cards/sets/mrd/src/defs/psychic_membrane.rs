use crate::ids::PSYCHIC_MEMBRANE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Psychic Membrane: Defender (This creature can't attack.)
// Whenever this creature blocks, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PSYCHIC_MEMBRANE,
        "Psychic Membrane",
        "{2}{U}",
        &["Wall"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever this creature blocks, you may draw a card."),
    )
}
