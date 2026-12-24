use crate::helpers::*;
use crate::ids::REAPER_OF_THE_WILDS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Reaper of the Wilds: Whenever another creature dies, scry 1.
// {B}: This creature gains deathtouch until end of turn.
// {1}{G}: This creature gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REAPER_OF_THE_WILDS,
        "Reaper of the Wilds",
        "{2}{B}{G}",
        &["Gorgon"],
        4,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().other()),
            vec![],
            Effect::scry(1),
        )
        .with_text("Whenever another creature dies, scry 1."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Deathtouch),
        )
        .with_text("{B}: This creature gains deathtouch until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Hexproof),
        )
        .with_text("{1}{G}: This creature gains hexproof until end of turn."),
    )
}
