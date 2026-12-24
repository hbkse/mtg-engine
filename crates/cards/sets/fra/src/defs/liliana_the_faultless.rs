use crate::helpers::*;
use crate::ids::LILIANA_THE_FAULTLESS;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Liliana the Faultless: Whenever another creature or planeswalker you control enters, you gain 1 life.
// {1}, {T}, Discard a card: Another target creature or planeswalker you control gains hexproof until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LILIANA_THE_FAULTLESS,
        "Liliana the Faultless",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(creature_or_planeswalker().you_control().other()),
            vec![],
            Effect::gain_life(1),
        )
        .with_text("Whenever another creature or planeswalker you control enters, you gain 1 life."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::object(creature_or_planeswalker().you_control().other())],
            Effect::gain_keyword(Objects::Target(0), Hexproof),
        )
        .with_text("{1}, {T}, Discard a card: Another target creature or planeswalker you control gains hexproof until end of turn."),
    )
}
