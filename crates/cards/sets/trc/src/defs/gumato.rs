use crate::helpers::*;
use crate::ids::GUMATO;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Gumato: Vigilance (Attacking doesn't cause this creature to tap.)
// {T}: Add {G}{G}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GUMATO, "Gumato", "{4}{G}", &["Ape", "Beast"], 4, 5)
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(vec![
            ManaType::Green,
            ManaType::Green,
            ManaType::Green,
        ]))))
}
