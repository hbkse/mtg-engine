use crate::ids::AVEN_WARHAWK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Aven Warhawk: Amplify 1 (As this creature enters, put a +1/+1 counter on it for each Bird and/or Soldier card you reveal in your hand.)
// Flying
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_WARHAWK,
        "Aven Warhawk",
        "{4}{W}",
        &["Bird", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::amplify(1))
    .with_keywords(&[Keyword::Flying])
}
