use crate::helpers::*;
use crate::ids::EXUBERANT_FIRESTOKER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Exuberant Firestoker: At the beginning of your end step, if you control a creature with power 5 or greater, you may have this creature deal 2 damage to target player or planeswalker.
// {T}: Add {C}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXUBERANT_FIRESTOKER,
        "Exuberant Firestoker",
        "{2}{R}",
        &["Human", "Druid", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::You),
            you_control_one(ObjectFilter::creature().min_power(5)),
            vec![TargetSpec::player_or_planeswalker()],
            // "You may ... target X" is a required target plus Optional.
            Effect::Optional {
                effect: Box::new(Effect::damage(2, 0)),
            },
        )
        .with_text("At the beginning of your end step, if you control a creature with power 5 or greater, you may have this creature deal 2 damage to target player or planeswalker."),
    )
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
}
