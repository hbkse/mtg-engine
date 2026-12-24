use crate::helpers::*;
use crate::ids::CLASS_4_TACTICAL_CUBE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::Predicate;

// Class-4 Tactical Cube: When this Spacecraft enters, create two 1/1 colorless Borg artifact creature tokens.
// Station (Tap another creature you control: Put charge counters equal to its power on this Spacecraft. Station only as a sorcery. It's an artifact creature at 7+.)
// 7+ | Flying
// Artifact creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLASS_4_TACTICAL_CUBE, "Class-4 Tactical Cube", "{4}")
        .with_subtypes(&["Spacecraft"])
        .with_pt(4, 4)
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("trc", token_ids::BORG), 2)).with_text(
                "When this Spacecraft enters, create two 1/1 colorless Borg artifact creature tokens.",
            ),
        )
        .with_ability(Ability::station())
        .station_symbol(
            7,
            vec![
                Ability::Keyword(Keyword::Flying),
                Ability::anthem(
                    creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                    1,
                    1,
                ),
            ],
            true,
        )
}
