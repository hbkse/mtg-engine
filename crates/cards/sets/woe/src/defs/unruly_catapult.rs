use crate::helpers::*;
use crate::ids::UNRULY_CATAPULT;
use mtg_engine_core::ability::Keyword::Defender;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};

// Unruly Catapult: Defender
// {T}: This creature deals 1 damage to each opponent.
// Whenever you cast an instant or sorcery spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNRULY_CATAPULT,
        "Unruly Catapult",
        "{2}{R}",
        &["Construct"],
        0,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Defender])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], damage_each_opponent(1))
            .with_text("{T}: This creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast an instant or sorcery spell, untap this creature."),
    )
}
