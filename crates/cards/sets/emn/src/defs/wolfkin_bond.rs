use crate::helpers::*;
use crate::ids::WOLFKIN_BOND;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wolfkin Bond: Enchant creature
// When this Aura enters, create a 2/2 green Wolf creature token.
// Enchanted creature gets +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WOLFKIN_BOND,
        "Wolfkin Bond",
        "{4}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m20", token_ids::WOLF_2_2_GREEN),
            1,
        ))
        .with_text("When this Aura enters, create a 2/2 green Wolf creature token."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
}
