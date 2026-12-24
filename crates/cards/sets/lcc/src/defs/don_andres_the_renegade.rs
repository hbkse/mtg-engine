use crate::helpers::*;
use crate::ids::DON_ANDRES_THE_RENEGADE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect};
use mtg_engine_core::target::ControllerFilter;

// Don Andres, the Renegade: Each creature you control but don't own gets +2/+2, has menace and deathtouch, and is a Pirate in addition to its other types.
// Whenever you cast a noncreature spell you don't own, create two tapped Treasure tokens.
pub fn card() -> CardDefinition {
    let stolen = || creatures_you_control().owned_by(ControllerFilter::Opponent);
    CardDefinition::creature(
        DON_ANDRES_THE_RENEGADE,
        "Don Andres, the Renegade",
        "{1}{U}{B}{R}",
        &["Vampire", "Pirate"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(stolen(), 2, 2))
    .with_ability(Ability::grant(stolen(), Menace))
    .with_ability(Ability::grant(stolen(), Deathtouch))
    .with_ability(Ability::Static(StaticAbility::SetCharacteristics {
        filter: stolen(),
        changes: CharacteristicChanges {
            add_subtypes: vec!["Pirate".to_string()],
            ..Default::default()
        },
    }))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell().owned_by(ControllerFilter::Opponent)),
            vec![],
            Effect::create_tokens(token("lci", token_ids::TREASURE), 2).tokens_tapped(),
        )
        .with_text("Whenever you cast a noncreature spell you don't own, create two tapped Treasure tokens."),
    )
}
