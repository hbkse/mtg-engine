use crate::helpers::*;
use crate::ids::ZHALFIRIN_VOID;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::Colorless;

// Zhalfirin Void: When this land enters, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::land(ZHALFIRIN_VOID, "Zhalfirin Void")
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text(
                "When this land enters, scry 1. (Look at the top card of your library. You may put that card on the bottom.)",
            ),
        )
        .with_ability(tap_mana_ability(Effect::add_mana(Colorless)))
}
