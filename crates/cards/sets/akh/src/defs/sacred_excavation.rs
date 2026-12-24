use crate::ids::SACRED_EXCAVATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sacred Excavation: Return up to two target cards with cycling from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SACRED_EXCAVATION, "Sacred Excavation", "{3}{U}").spell(
        vec![
            TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_keyword_ability(KeywordAbility::Cycling, true),
            )
            .up_to(Amount::Fixed(2)),
        ],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
