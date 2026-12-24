use crate::helpers::*;
use crate::ids::BALOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Balor: Flying
// Whenever this creature attacks or dies, choose one or more. Each mode must target a different player.
// • Target opponent draws three cards, then discards three cards at random.
// • Target opponent sacrifices a nontoken artifact of their choice.
// • This creature deals damage to target opponent equal to the number of cards in their hand.
pub fn card() -> CardDefinition {
    // Rule 115.3, as the text says: each mode's player is a different one.
    let target_opponent = || vec![TargetSpec::opponent().each_different()];
    CardDefinition::creature(BALOR, "Balor", "{3}{R}{R}", &["Demon"], 5, 5)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered_modal_choose(
                Trigger::AnyOf(vec![Trigger::this_attacks(), Trigger::this_dies()]),
                None,
                3,
                vec![
                    (
                        target_opponent(),
                        Effect::seq(vec![
                            Effect::DrawCards {
                                player: PlayerRef::Target(0),
                                count: Amount::Fixed(3),
                            },
                            Effect::DiscardAtRandom {
                                player: PlayerRef::Target(0),
                                count: Amount::Fixed(3),
                            },
                        ]),
                    ),
                    (
                        target_opponent(),
                        Effect::PlayerSacrifices {
                            player: PlayerRef::Target(0),
                            filter: ObjectFilter::permanent()
                                .with_type(CardType::Artifact)
                                .token(false),
                            count: Amount::Fixed(1),
                        },
                    ),
                    (
                        target_opponent(),
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: count(ObjectFilter::card_in_hand().controlled_by_target(0)),
                        },
                    ),
                ],
            )
            .choosing_at_least(1)
            .with_text("Whenever this creature attacks or dies, choose one or more. Each mode must target a different player.\n• Target opponent draws three cards, then discards three cards at random.\n• Target opponent sacrifices a nontoken artifact of their choice.\n• This creature deals damage to target opponent equal to the number of cards in their hand."),
        )
}
