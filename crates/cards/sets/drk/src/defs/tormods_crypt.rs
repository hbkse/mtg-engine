use crate::ids::TORMODS_CRYPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tormod's Crypt: {T}, Sacrifice this artifact: Exile target player's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TORMODS_CRYPT, "Tormod's Crypt", "{0}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::player()],
            Effect::exile(Objects::Matching(
                ObjectFilter::card_in_graveyard().controlled_by_target(0),
            )),
        )
        .with_text("{T}, Sacrifice this artifact: Exile target player's graveyard."),
    )
}
