use crate::helpers::*;
use crate::ids::FEARLESS_LIBERATOR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fearless Liberator: Boast — {2}{R}: Create a 2/1 red Dwarf Berserker creature token. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEARLESS_LIBERATOR,
        "Fearless Liberator",
        "{1}{R}",
        &["Dwarf", "Berserker"],
        2,
        1,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{2}{R}")],
            vec![],
            Effect::create_tokens(token("khm", token_ids::DWARF_BERSERKER), 1),
        )
        .with_text("Boast — {2}{R}: Create a 2/1 red Dwarf Berserker creature token."),
    )
}
