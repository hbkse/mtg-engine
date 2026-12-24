use crate::helpers::*;
use crate::ids::FELIDAR_RETREAT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;

// Felidar Retreat: Landfall — Whenever a land you control enters, choose one — Create a 2/2 white Cat Beast creature token; or put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FELIDAR_RETREAT, "Felidar Retreat", "{3}{W}").with_ability(
        Ability::triggered_modal(
            landfall(),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(
                        token("fdn", token_ids::CAT_BEAST),
                        1,
                    ),
                ),
                (
                    vec![],
                    Effect::seq(vec![
                        Effect::PutCounters {
                            on: Objects::Matching(creatures_you_control()),
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::Fixed(1),
                        },
                        Effect::gain_keyword(
                            Objects::Matching(creatures_you_control()),
                            Vigilance,
                        ),
                    ]),
                ),
            ],
            false,
        ).with_text("Landfall — Whenever a land you control enters, choose one —\n• Create a 2/2 white Cat Beast creature token.\n• Put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end of turn.")
    )
}
