use crate::helpers::*;
use crate::ids::KNIGHTLY_VALOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Knightly Valor: Enchant creature
// When this Aura enters, create a 2/2 white Knight creature token with vigilance. (Attacking doesn't cause it to tap.)
// Enchanted creature gets +2/+2 and has vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KNIGHTLY_VALOR,
        "Knightly Valor",
        "{4}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("ori", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
            1,
        ))
        .with_text(
            "When this Aura enters, create a 2/2 white Knight creature token with vigilance.",
        ),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
}
