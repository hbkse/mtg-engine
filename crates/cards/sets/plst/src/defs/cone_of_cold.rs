use crate::helpers::*;
use crate::ids::CONE_OF_COLD;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Cone of Cold: Roll a d20.
// 1—9 | Tap all creatures your opponents control.
// 10—19 | Tap all creatures your opponents control. Those creatures don't untap during their controllers' next untap steps.
// 20 | Tap all creatures your opponents control. Those creatures don't untap during their controllers' next untap steps. Until your next turn, creatures your opponents control enter tapped.
pub fn card() -> CardDefinition {
    let tap = || {
        Effect::seq(vec![
            Effect::call("those", Objects::Matching(opponents_creatures())),
            Effect::Tap(Objects::named("those")),
        ])
    };
    // "Those creatures" are the ones there now (611.2c), already tapped ones
    // included.
    let freeze = || {
        Effect::seq(vec![
            tap(),
            Effect::doesnt_untap_during_next_untap_step(Objects::named("those"), None),
        ])
    };
    // Rules 706.1 / 706.3a.
    CardDefinition::sorcery(CONE_OF_COLD, "Cone of Cold", "{3}{U}").spell(
        vec![],
        Effect::roll_die(
            20,
            vec![
                (1, 9, tap()),
                (10, 19, freeze()),
                (
                    20,
                    20,
                    Effect::seq(vec![
                        freeze(),
                        // Rule 611.2c: a rule for the creatures that enter.
                        Effect::UntilYourNextTurn(Box::new(Effect::grant_player_abilities(vec![
                            Ability::Static(StaticAbility::EntersTapped {
                                filter: opponents_creatures(),
                            }),
                        ]))),
                    ]),
                ),
            ],
        ),
    )
}
