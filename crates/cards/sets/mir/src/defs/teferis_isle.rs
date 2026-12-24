use crate::helpers::*;
use crate::ids::TEFERIS_ISLE;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Teferi's Isle: Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
// Teferi's Isle enters tapped.
// {T}: Add {U}{U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(TEFERIS_ISLE, "Teferi's Isle")
        .legendary()
        .with_keywords(&[Keyword::Phasing])
        .with_ability(Ability::enters_tapped())
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Fixed(vec![ManaType::Blue, ManaType::Blue])),
        ))
}
