use crate::helpers::token;
use crate::ids::ETHERIUM_SPINNER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Etherium Spinner: Whenever you cast a spell with mana value 4 or greater, create a 1/1 colorless Thopter artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ETHERIUM_SPINNER,
        "Etherium Spinner",
        "{2}{U}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            // Rule 202.3e: an {X} counts as the X chosen for the spell.
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            vec![],
            Effect::create_tokens(token("mh2", token_ids::THOPTER_1_1_COLORLESS), 1),
        )
        .with_text("Whenever you cast a spell with mana value 4 or greater, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
}
