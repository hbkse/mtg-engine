use crate::helpers::*;
use crate::ids::VIRTUE_OF_LOYALTY_ARDENVALE_FEALTY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::turn::Step;

// Virtue of Loyalty: At the beginning of your end step, put a +1/+1 counter on each creature you control. Untap those creatures.
// // Ardenvale Fealty: Create a 2/2 white Knight creature token with vigilance. (Then exile this card. You may cast the enchantment later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        VIRTUE_OF_LOYALTY_ARDENVALE_FEALTY,
        "Virtue of Loyalty",
        "{3}{W}{W}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![],
            Effect::seq(vec![
                plus_one(Objects::Matching(creatures_you_control()), 1),
                Effect::Untap(Objects::Matching(creatures_you_control())),
            ]),
        )
        .with_text("At the beginning of your end step, put a +1/+1 counter on each creature you control. Untap those creatures."),
    )
    .with_adventure(
        CardDefinition::instant(
            VIRTUE_OF_LOYALTY_ARDENVALE_FEALTY,
            "Ardenvale Fealty",
            "{1}{W}",
        )
        .with_subtypes(&["Adventure"])
        .spell(
            vec![],
            Effect::create_tokens(token("woe", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1),
        ),
    )
}
