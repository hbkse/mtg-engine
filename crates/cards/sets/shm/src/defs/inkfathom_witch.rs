use crate::helpers::*;
use crate::ids::INKFATHOM_WITCH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Inkfathom Witch: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// {2}{U}{B}: Each unblocked creature has base power and toughness 4/1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INKFATHOM_WITCH,
        "Inkfathom Witch",
        "{1}{U/B}",
        &["Merfolk", "Wizard"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}{B}")],
            vec![],
            // Rules 509.1h / 611.2c: the creatures unblocked as it resolves.
            Effect::set_base_power_toughness(
                Objects::Matching(ObjectFilter::creature().unblocked()),
                Amount::Fixed(4),
                Amount::Fixed(1),
                true,
            ),
        )
        .with_text("{2}{U}{B}: Each unblocked creature has base power and toughness 4/1 until end of turn."),
    )
}
