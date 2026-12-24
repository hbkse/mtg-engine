use crate::helpers::*;
use crate::ids::SIGIL_OF_THE_EMPTY_THRONE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sigil of the Empty Throne: Whenever you cast an enchantment spell, create a 4/4 white Angel creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        SIGIL_OF_THE_EMPTY_THRONE,
        "Sigil of the Empty Throne",
        "{3}{W}{W}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Enchantment)),
            vec![],
            Effect::create_tokens(token("ori", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
        )
        .with_text("Whenever you cast an enchantment spell, create a 4/4 white Angel creature token with flying."),
    )
}
