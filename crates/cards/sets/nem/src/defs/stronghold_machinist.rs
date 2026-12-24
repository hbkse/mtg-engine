use crate::helpers::*;
use crate::ids::STRONGHOLD_MACHINIST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Stronghold Machinist: {U}{U}, {T}, Discard a card: Counter target noncreature spell.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STRONGHOLD_MACHINIST,
        "Stronghold Machinist",
        "{2}{U}",
        &["Human", "Spellshaper"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{U}{U}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(noncreature_spell())],
            Effect::counter(0),
        )
        .with_text("{U}{U}, {T}, Discard a card: Counter target noncreature spell."),
    )
}
