use crate::helpers::*;
use crate::ids::HENGE_GUARDIAN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Effect, Objects};

// Henge Guardian: {2}: This creature gains trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HENGE_GUARDIAN,
        "Henge Guardian",
        "{5}",
        &["Dragon", "Wurm"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{2}")],
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Trample),
        )
        .with_text("{2}: This creature gains trample until end of turn."),
    )
}
