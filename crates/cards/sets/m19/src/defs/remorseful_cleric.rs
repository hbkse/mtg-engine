use crate::ids::REMORSEFUL_CLERIC;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Remorseful Cleric: Flying
// Sacrifice this creature: Exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REMORSEFUL_CLERIC,
        "Remorseful Cleric",
        "{1}{W}",
        &["Spirit", "Cleric"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().controlled_by_target(0),
            )),
        )
        .with_text("Sacrifice this creature: Exile target player's graveyard."),
    )
}
