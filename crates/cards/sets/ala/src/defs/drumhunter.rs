use crate::helpers::*;
use crate::ids::DRUMHUNTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Drumhunter: At the beginning of your end step, if you control a creature with power 5 or greater, you may draw a card.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRUMHUNTER,
        "Drumhunter",
        "{3}{G}",
        &["Human", "Druid", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            you_control_one(ObjectFilter::creature().min_power(5)),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("At the beginning of your end step, if you control a creature with power 5 or greater, you may draw a card."),
    )
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
