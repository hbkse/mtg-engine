use crate::helpers::*;
use crate::ids::BRIMSTONE_TREBUCHET;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Brimstone Trebuchet: Defender, reach
// {T}: This creature deals 1 damage to each opponent.
// Whenever a Knight you control enters, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRIMSTONE_TREBUCHET,
        "Brimstone Trebuchet",
        "{2}{R}",
        &["Wall"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Defender, Reach])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], damage_each_opponent(1))
            .with_text("{T}: This creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().subtype("Knight").you_control()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever a Knight you control enters, untap this creature."),
    )
}
