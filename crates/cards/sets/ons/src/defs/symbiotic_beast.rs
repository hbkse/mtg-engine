use crate::helpers::*;
use crate::ids::SYMBIOTIC_BEAST;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Symbiotic Beast: When this creature dies, create four 1/1 green Insect creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SYMBIOTIC_BEAST,
        "Symbiotic Beast",
        "{4}{G}{G}",
        &["Insect", "Beast"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens(token("ons", token_ids::INSECT_1_1_GREEN), 4),
        )
        .with_text("When this creature dies, create four 1/1 green Insect creature tokens."),
    )
}
