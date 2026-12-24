use crate::helpers::*;
use crate::ids::GLIMMER_SEEKER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Glimmer Seeker: Survival — At the beginning of your second main phase, if this creature is tapped, draw a card if you control a Glimmer creature. If you don't control a Glimmer creature, create a 1/1 white Glimmer enchantment creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLIMMER_SEEKER,
        "Glimmer Seeker",
        "{2}{W}",
        &["Human", "Survivor"],
        3,
        3,
    )
    .with_ability(survival(
        vec![],
        Effect::if_else(
            you_control_one(ObjectFilter::creature().you_control().subtype("Glimmer")),
            Effect::draw(1),
            create_glimmer(),
        ),
        "Survival — At the beginning of your second main phase, if this creature is tapped, draw a card if you control a Glimmer creature. If you don't control a Glimmer creature, create a 1/1 white Glimmer enchantment creature token.",
    ))
}
