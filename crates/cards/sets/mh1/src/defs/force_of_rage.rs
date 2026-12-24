use crate::helpers::*;
use crate::ids::FORCE_OF_RAGE;
use crate::token_ids;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;

// Force of Rage: If it's not your turn, you may exile a red card from your hand rather than pay this spell's mana cost.
// Create two 3/1 red Elemental creature tokens with trample and haste. Sacrifice those tokens at the beginning of your next upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FORCE_OF_RAGE, "Force of Rage", "{1}{R}{R}")
        .with_ability(ice_age::pitch_on_others_turns(Color::Red))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("mh1", token_ids::ELEMENTAL_3_1_RED_TRAMPLE_HASTE), 2)
                    .named("created"),
                // Rule 603.7c: the tokens this made.
                Effect::delayed(
                    DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                    Effect::sacrifice(Objects::named("created")),
                ),
            ]),
        )
}
