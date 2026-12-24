use crate::ids::RUNIC_REPETITION;
use mtg_engine_core::ability::KeywordAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Runic Repetition: Return target exiled card with flashback you own to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RUNIC_REPETITION, "Runic Repetition", "{2}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_exile()
                .you_own()
                .with_keyword_ability(KeywordAbility::Flashback, true),
        )],
        Effect::ReturnToHand(Objects::Target(0)),
    )
}
