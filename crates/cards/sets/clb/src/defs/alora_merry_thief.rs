use crate::helpers::*;
use crate::ids::ALORA_MERRY_THIEF;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Alora, Merry Thief: Whenever you attack, up to one target attacking creature can't be blocked this turn. Return that creature to its owner's hand at the beginning of the next end step.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ALORA_MERRY_THIEF, "Alora, Merry Thief", "{2}{U}", &["Halfling", "Rogue"], 3, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![TargetSpec::object(ObjectFilter::creature().attacking()).optional()],
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                    // Rule 400.7: only if it's still on the battlefield.
                    at_next_end_step(Effect::ReturnToHand(Objects::Target(0))),
                ]),
            )
            .with_text("Whenever you attack, up to one target attacking creature can't be blocked this turn. Return that creature to its owner's hand at the beginning of the next end step."),
        )
        .with_keywords(&[Keyword::ChooseABackground])
}
