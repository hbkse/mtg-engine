use crate::helpers::*;
use crate::ids::CRYPTIC_GATEWAY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cryptic Gateway: Tap two untapped creatures you control: You may put a creature card from your hand that shares a creature type with each creature tapped this way onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CRYPTIC_GATEWAY, "Cryptic Gateway", "{5}").with_ability(
        Ability::activated(
            vec![Cost::tap_matching(
                ObjectFilter::creature().you_control(),
                2,
            )],
            vec![],
            may_put_from_hand(
                ObjectFilter::card_in_hand()
                    .with_type(CardType::Creature)
                    .shares_with_each(
                        SharedQuality::CreatureType,
                        ObjectFilter::permanent().among(Objects::PaidForCost),
                    ),
            ),
        )
        .with_text("Tap two untapped creatures you control: You may put a creature card from your hand that shares a creature type with each creature tapped this way onto the battlefield."),
    )
}
