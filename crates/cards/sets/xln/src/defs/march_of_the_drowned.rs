use crate::ids::MARCH_OF_THE_DROWNED;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// March of the Drowned: Choose one —
// • Return target creature card from your graveyard to your hand.
// • Return two target Pirate cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MARCH_OF_THE_DROWNED, "March of the Drowned", "{B}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .with_type(CardType::Creature)
                    .you_control(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .subtype("Pirate")
                        .you_control(),
                )
                .exactly(Amount::Fixed(2)),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
