use crate::helpers::*;
use crate::ids::VALGAVOTHS_LAIR;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword::Hexproof};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Valgavoth's Lair: Hexproof
// This land enters tapped. As it enters, choose a color.
// {T}: Add one mana of the chosen color.
pub fn card() -> CardDefinition {
    CardDefinition::land(VALGAVOTHS_LAIR, "Valgavoth's Lair")
        .also_type(CardType::Enchantment)
        .with_keywords(&[Hexproof])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(tap_mana_ability(Effect::produce(
            ManaProduce::ChosenColor { count: 1.into() },
        )))
}
