use crate::helpers::*;
use crate::ids::MANA_GEODE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mana Geode: When this artifact enters, scry 1.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MANA_GEODE, "Mana Geode", "{3}")
        .with_ability(
            Ability::when_enters(Effect::scry(1)).with_text("When this artifact enters, scry 1."),
        )
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
