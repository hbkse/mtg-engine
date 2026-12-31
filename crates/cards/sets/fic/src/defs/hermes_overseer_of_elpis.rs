use crate::helpers::*;
use crate::ids::HERMES_OVERSEER_OF_ELPIS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Hermes, Overseer of Elpis: Whenever you cast a noncreature spell, create a 1/1 blue Bird creature token with flying and vigilance.
// Whenever you attack with one or more Birds, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HERMES_OVERSEER_OF_ELPIS, "Hermes, Overseer of Elpis", "{3}{U}", &["Elder", "Wizard"], 2, 4)
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::create_tokens(token("fic", token_ids::BIRD_1_1_BLUE_FLYING_VIGILANCE), 1),
        )
        .with_text("Whenever you cast a noncreature spell, create a 1/1 blue Bird creature token with flying and vigilance."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::attack_with(Who::You, ObjectFilter::permanent().subtype("Bird"), 1),
            vec![],
            Effect::scry(2),
        )
        .with_text("Whenever you attack with one or more Birds, scry 2."),
    )
}
