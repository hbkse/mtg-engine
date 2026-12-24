use crate::helpers::*;
use crate::ids::SORCERESSS_SCHEMES;
use mtg_engine_core::ability::{Ability, KeywordAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sorceress's Schemes: Return target instant or sorcery card from your graveyard or exiled card with flashback you own to your hand. Add {R}.
// Flashback {4}{R} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SORCERESSS_SCHEMES, "Sorceress's Schemes", "{3}{R}")
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    instant_or_sorcery_in_your_graveyard(),
                    ObjectFilter::card_in_exile()
                        .you_own()
                        .with_keyword_ability(KeywordAbility::Flashback, true),
                ]),
            )],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                // Not a mana ability: a spell adding mana (605.5b).
                Effect::produce(ManaProduce::Fixed(vec![ManaType::Red])),
            ]),
        )
        .with_ability(Ability::flashback("{4}{R}"))
}
