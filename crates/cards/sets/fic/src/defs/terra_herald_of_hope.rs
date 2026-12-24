use crate::helpers::*;
use crate::ids::TERRA_HERALD_OF_HOPE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Terra, Herald of Hope: Trance — At the beginning of combat on your turn, mill two cards. Terra gains flying until end of turn.
// Whenever Terra deals combat damage to a player, you may pay {2}. When you do, return target creature card with power 3 or less from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TERRA_HERALD_OF_HOPE, "Terra, Herald of Hope", "{R}{W}{B}", &["Human", "Wizard", "Warrior"], 3, 3)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(2),
                    },
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                ]),
            )
            .with_text("Trance — At the beginning of combat on your turn, mill two cards. Terra gains flying until end of turn."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana { mana: cost("{2}"), life: 0 },
                    // Rule 603.12: its target is chosen once it's paid.
                    then: Some(Box::new(Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            creature_card_in_your_graveyard().max_power(3),
                        )],
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        }),
                    })),
                    otherwise: None,
                },
            )
            .with_text("Whenever Terra deals combat damage to a player, you may pay {2}. When you do, return target creature card with power 3 or less from your graveyard to the battlefield tapped."),
        )
}
