use crate::ids::MILLIKIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;

// Millikin: {T}, Mill a card: Add {C}. (Activate only as an instant. To mill a card, put the top card of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(MILLIKIN, "Millikin", "{2}", &["Construct"], 0, 1)
        .also_type(CardType::Artifact)
        // Rule 605.1a: a cost that moves a card from a library: not a mana ability.
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::Mill(1)],
                vec![],
                Effect::add_mana(ManaType::Colorless),
            )
            .activate_only_as_instant()
            .with_text("{T}, Mill a card: Add {C}."),
        )
}
