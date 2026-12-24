use crate::helpers::*;
use crate::ids::THE_GIRL_IN_THE_FIREPLACE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::state::DelayedAt;

// The Girl in the Fireplace: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 1/1 white Human Noble creature token with vanishing 3 and "Prevent all damage that would be dealt to this token."
// II — Create a 2/2 white Horse creature token with "Doctors you control have horsemanship." (They can't be blocked except by creatures with horsemanship.)
// III — Whenever a creature you control deals combat damage to a player this turn, time travel.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_GIRL_IN_THE_FIREPLACE, "The Girl in the Fireplace", "{2}{W}")
    .with_ability(
        Ability::chapter(
            &[1],
            vec![],
            Effect::create_tokens(token("who", token_ids::HUMAN_NOBLE), 1),
        )
        .with_text("I — Create a 1/1 white Human Noble creature token with vanishing 3 and \"Prevent all damage that would be dealt to this token.\""),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::create_tokens(token("who", token_ids::HORSE_2_2_WHITE), 1),
        )
        .with_text("II — Create a 2/2 white Horse creature token with \"Doctors you control have horsemanship.\""),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::deals_damage(
                    creatures_you_control(),
                    Some(true),
                    DamageRecipient::Player(Who::Any),
                ))),
                Effect::time_travel(),
            ),
        )
        .with_text("III — Whenever a creature you control deals combat damage to a player this turn, time travel."),
    )
}
