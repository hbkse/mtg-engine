use crate::ids::TOMBFIRE;
use mtg_engine_core::ability::KeywordAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tombfire: Target player exiles all cards with flashback from their graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TOMBFIRE, "Tombfire", "{B}").spell(
        vec![TargetSpec::player()],
        Effect::exile(Objects::Matching(
            ObjectFilter::card_in_graveyard()
                .controlled_by_target(0)
                .with_keyword_ability(KeywordAbility::Flashback, true),
        )),
    )
}
