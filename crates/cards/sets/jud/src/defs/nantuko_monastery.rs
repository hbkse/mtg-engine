use crate::helpers::*;
use crate::ids::NANTUKO_MONASTERY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::state::ContinuousEffectKind;

// Nantuko Monastery: {T}: Add {C}.
// Threshold — {G}{W}: This land becomes a 4/4 green and white Insect Monk creature with first strike until end of turn. It's still a land. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::land(NANTUKO_MONASTERY, "Nantuko Monastery")
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(threshold_activated(vec![mana("{G}{W}")], vec![], Effect::until_end_of_turn(Objects::This, ContinuousEffectKind::Characteristics(CharacteristicChanges { add_types: vec![CardType::Creature], add_subtypes: strings(&["Insect", "Monk"]), set_colors: Some(vec![Color::Green, Color::White]), add_abilities: vec![Ability::Keyword(Keyword::FirstStrike)], set_base_pt: Some((4, 4)), ..Default::default() }))).with_text("Threshold — {G}{W}: This land becomes a 4/4 green and white Insect Monk creature with first strike until end of turn. It's still a land. Activate only if there are seven or more cards in your graveyard."))
}
