use crate::helpers::*;
use crate::ids::ETERNAL_TASKMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eternal Taskmaster: This creature enters tapped.
// Whenever this creature attacks, you may pay {2}{B}. If you do, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ETERNAL_TASKMASTER, "Eternal Taskmaster", "{1}{B}", &["Zombie"], 2, 3)
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(creature_card_in_your_graveyard())],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{2}{B}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::ReturnToHand(Objects::Target(0)))),
                    otherwise: None,
                },
            )
            .with_text("Whenever this creature attacks, you may pay {2}{B}. If you do, return target creature card from your graveyard to your hand."),
        )
}
