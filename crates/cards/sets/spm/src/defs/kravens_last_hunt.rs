use crate::helpers::*;
use crate::ids::KRAVENS_LAST_HUNT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Kraven's Last Hunt: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Mill five cards. When you do, this Saga deals damage equal to the greatest power among creature cards in your graveyard to target creature.
// II — Target creature you control gets +2/+2 until end of turn.
// III — Return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::saga(KRAVENS_LAST_HUNT, "Kraven's Last Hunt", "{3}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(5),
                    },
                    // Rule 603.12: "when you do" is a reflexive trigger.
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::creature()],
                        effect: Box::new(Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Target(0),
                            amount: Amount::Aggregate {
                                over: Objects::Matching(creature_card_in_your_graveyard()),
                                what: Aggregate::GreatestPower,
                            },
                        }),
                    },
                ]),
            )
            .with_text("I — Mill five cards. When you do, this Saga deals damage equal to the greatest power among creature cards in your graveyard to target creature."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![TargetSpec::creature().you_control()],
                Effect::pump(0, 2, 2),
            )
            .with_text("II — Target creature you control gets +2/+2 until end of turn."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::ReturnToHand(Objects::Target(0)),
            )
            .with_text("III — Return target creature card from your graveyard to your hand."),
        )
}
