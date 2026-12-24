use crate::helpers::*;
use crate::ids::CUSTODI_SOULBINDERS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Custodi Soulbinders: This creature enters with X +1/+1 counters on it, where X is the number of other creatures on the battlefield.
// {2}{W}, Remove a +1/+1 counter from this creature: Create a 1/1 white Spirit creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CUSTODI_SOULBINDERS,
        "Custodi Soulbinders",
        "{3}{W}",
        &["Human", "Cleric"],
        0,
        0,
    )
    .with_ability(enters_with_plus_one_counters(count(
        ObjectFilter::creature().other(),
    )))
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), remove_plus_one_counter()],
            vec![],
            Effect::create_tokens(token("cns", token_ids::SPIRIT_1_1_WHITE_FLYING), 1),
        )
        .with_text("{2}{W}, Remove a +1/+1 counter from this creature: Create a 1/1 white Spirit creature token with flying."),
    )
}
