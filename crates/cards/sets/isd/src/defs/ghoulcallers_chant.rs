use crate::ids::GHOULCALLERS_CHANT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Ghoulcaller's Chant: Choose one —
// • Return target creature card from your graveyard to your hand.
// • Return two target Zombie cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GHOULCALLERS_CHANT, "Ghoulcaller's Chant", "{B}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            vec![
                TargetSpec::object(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .subtype("Zombie"),
                )
                .exactly(Amount::Fixed(2)),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
