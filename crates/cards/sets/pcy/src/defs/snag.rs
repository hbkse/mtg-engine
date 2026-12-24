use crate::helpers::*;
use crate::ids::SNAG;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Snag: You may discard a Forest card rather than pay this spell's mana cost.
// Prevent all combat damage that would be dealt by unblocked creatures this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SNAG, "Snag", "{3}{G}")
        // Rule 118.9.
        .with_ability(Ability::AlternativeCost {
            cost: cost("{0}"),
            condition: None,
            additional: vec![Cost::DiscardMatching(
                ObjectFilter::card_in_hand().subtype("Forest"),
            )],
            spend_only_mana_from: None,
        })
        // Rules 611.2c / 615.9: whichever creatures are unblocked as they
        // would deal the damage.
        .spell(
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: Some(ObjectFilter::creature().attacking().unblocked()),
                amount: Default::default(),
                then: None,
            })]),
        )
}
