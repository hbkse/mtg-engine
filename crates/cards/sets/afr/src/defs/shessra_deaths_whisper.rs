use crate::helpers::*;
use crate::ids::SHESSRA_DEATHS_WHISPER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Shessra, Death's Whisper: Bewitching Whispers — When Shessra enters, target creature blocks this turn if able.
// Whispers of the Grave — At the beginning of your end step, if a creature died this turn, you may pay 2 life. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHESSRA_DEATHS_WHISPER,
        "Shessra, Death's Whisper",
        "{2}{B}{G}",
        &["Human", "Elf", "Warlock"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
        )
        .with_text("Bewitching Whispers — When Shessra enters, target creature blocks this turn if able."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            Condition::creature_died_this_turn(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost(""),
                    life: 2,
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whispers of the Grave — At the beginning of your end step, if a creature died this turn, you may pay 2 life. If you do, draw a card."),
    )
}
