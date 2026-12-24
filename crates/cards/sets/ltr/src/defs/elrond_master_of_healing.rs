use crate::helpers::*;
use crate::ids::ELROND_MASTER_OF_HEALING;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Elrond, Master of Healing: Whenever you scry, put a +1/+1 counter on each of up to X target creatures, where X is the number of cards looked at while scrying this way.
// Whenever a creature you control with a +1/+1 counter on it becomes the target of a spell or ability an opponent controls, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELROND_MASTER_OF_HEALING,
        "Elrond, Master of Healing",
        "{2}{G}{U}",
        &["Elf", "Noble"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::scries(Who::You),
            vec![TargetSpec::creature().up_to(Amount::EventAmount)],
            plus_one_counter_on(Objects::EachTarget),
        )
        .with_text("Whenever you scry, put a +1/+1 counter on each of up to X target creatures, where X is the number of cards looked at while scrying this way."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(
                creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
                Who::Opponent,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("Whenever a creature you control with a +1/+1 counter on it becomes the target of a spell or ability an opponent controls, you may draw a card."),
    )
}
