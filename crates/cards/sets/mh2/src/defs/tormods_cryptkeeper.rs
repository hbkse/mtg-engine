use crate::ids::TORMODS_CRYPTKEEPER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tormod's Cryptkeeper: Vigilance
// {T}, Sacrifice this creature: Exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TORMODS_CRYPTKEEPER,
        "Tormod's Cryptkeeper",
        "{3}",
        &["Golem"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().controlled_by_target(0),
            )),
        )
        .with_text("{T}, Sacrifice this creature: Exile target player's graveyard."),
    )
}
