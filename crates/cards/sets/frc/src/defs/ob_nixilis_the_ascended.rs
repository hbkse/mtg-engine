use crate::helpers::*;
use crate::ids::OB_NIXILIS_THE_ASCENDED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::turn::Step;

// Ob Nixilis, the Ascended: Flying
// When Ob Nixilis enters, destroy all tapped creatures your opponents control. You gain 1 life for each creature destroyed this way.
// At the beginning of each end step, if you gained life this turn, create a 4/4 white Angel creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OB_NIXILIS_THE_ASCENDED,
        "Ob Nixilis, the Ascended",
        "{5}{W}{W}",
        &["Angel"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::Destroy(Objects::Matching(opponents_creature().tapped(true)))
                .named("destroyed"),
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("destroyed"),
            },
        ]))
        .with_text("When Ob Nixilis enters, destroy all tapped creatures your opponents control. You gain 1 life for each creature destroyed this way."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            gained_life_this_turn(),
            vec![],
            Effect::create_tokens(token("frc", token_ids::ANGEL_4_4_WHITE_FLYING), 1),
        )
        .with_text("At the beginning of each end step, if you gained life this turn, create a 4/4 white Angel creature token with flying."),
    )
}
