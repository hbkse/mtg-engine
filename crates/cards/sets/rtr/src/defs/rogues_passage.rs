use crate::ids::ROGUES_PASSAGE;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::{ManaCost, ManaType::*};
use mtg_engine_core::target::TargetSpec;

// Rogue's Passage: {T}: Add {C}. {4}, {T}: Target creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(ROGUES_PASSAGE, "Rogue's Passage")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{4}").unwrap()), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            )
            .with_text("{4}, {T}: Target creature can't be blocked this turn."),
        )
}
