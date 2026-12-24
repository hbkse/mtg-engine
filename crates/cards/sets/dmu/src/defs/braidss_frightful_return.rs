use crate::helpers::*;
use crate::ids::BRAIDSS_FRIGHTFUL_RETURN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Braids's Frightful Return: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I — You may sacrifice a creature. If you do, each opponent discards a card.
// II — Return target creature card from your graveyard to your hand.
// III — Target opponent may sacrifice a nonland, nontoken permanent of their choice. If they don't, they lose 2 life and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::saga(
        BRAIDSS_FRIGHTFUL_RETURN,
        "Braids's Frightful Return",
        "{2}{B}",
    )
    .with_ability(Ability::read_ahead())
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control(),
                },
                then: Some(Box::new(Effect::Discard {
                    player: PlayerRef::EachOpponent,
                    count: Some(Amount::Fixed(1)),
                })),
                otherwise: None,
            },
        )
        .with_text("I — You may sacrifice a creature. If you do, each opponent discards a card."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("II — Return target creature card from your graveyard to your hand."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![TargetSpec::opponent()],
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::Sacrifice {
                    filter: nonland_permanent().token(false),
                },
                then: None,
                otherwise: Some(Box::new(Effect::seq(vec![
                    lose(2, PlayerRef::Target(0)),
                    Effect::draw(1),
                ]))),
            },
        )
        .with_text("III — Target opponent may sacrifice a nonland, nontoken permanent of their choice. If they don't, they lose 2 life and you draw a card."),
    )
}
