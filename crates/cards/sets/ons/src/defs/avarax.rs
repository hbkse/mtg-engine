use crate::helpers::*;
use crate::ids::AVARAX;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Avarax: Haste
// When this creature enters, you may search your library for a card named Avarax, reveal it, put it into your hand, then shuffle.
// {1}{R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AVARAX, "Avarax", "{3}{R}{R}", &["Beast"], 3, 3)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::when_enters(may_search_for_named("Avarax"))
                .with_text("When this creature enters, you may search your library for a card named Avarax, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::activated(vec![mana("{1}{R}")], vec![], Effect::pump_self(1, 0))
                .with_text("{1}{R}: This creature gets +1/+0 until end of turn."),
        )
}
