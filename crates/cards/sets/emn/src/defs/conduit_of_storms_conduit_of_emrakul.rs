use crate::helpers::*;
use crate::ids::CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// Conduit of Storms: Whenever this creature attacks, add {R} at the beginning of your next main phase this turn.
// {3}{R}{R}: Transform this creature.
// // Conduit of Emrakul: Whenever this creature attacks, add {C}{C} at the beginning of your next main phase this turn.
fn attack_mana(mana: Vec<ManaType>, text: &str) -> Ability {
    Ability::when_attacks(Effect::Delayed {
        at: DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
            Trigger::step_begins(Step::PrecombatMain, Who::You),
            Trigger::step_begins(Step::PostcombatMain, Who::You),
        ]))),
        effect: Box::new(Effect::produce(ManaProduce::Fixed(mana))),
        targets: vec![],
        this_turn: true,
    })
    .with_text(text)
}

pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL,
        "Conduit of Storms",
        "{2}{R}",
        &["Werewolf", "Horror"],
        2,
        3,
    )
    .with_ability(attack_mana(
        vec![ManaType::Red],
        "Whenever this creature attacks, add {R} at the beginning of your next main phase this turn.",
    ))
    .with_ability(transform_this_creature("{3}{R}{R}"))
    .with_back_face(
        CardDefinition::creature(
            CONDUIT_OF_STORMS_CONDUIT_OF_EMRAKUL,
            "Conduit of Emrakul",
            "",
            &["Eldrazi", "Werewolf"],
            5,
            4,
        )
        .with_ability(attack_mana(
            vec![ManaType::Colorless, ManaType::Colorless],
            "Whenever this creature attacks, add {C}{C} at the beginning of your next main phase this turn.",
        )),
    )
}
