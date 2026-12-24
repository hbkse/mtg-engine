use crate::helpers::*;
use crate::ids::DESOLATE_LIGHTHOUSE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::*;

// Desolate Lighthouse: {T}: Add {C}.
// {1}{U}{R}, {T}: Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(DESOLATE_LIGHTHOUSE, "Desolate Lighthouse")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(vec![mana("{1}{U}{R}"), Cost::Tap], vec![], loot())
                .with_text("{1}{U}{R}, {T}: Draw a card, then discard a card."),
        )
}
