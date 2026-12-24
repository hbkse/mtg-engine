use crate::helpers::*;
use crate::ids::OVERWHELMING_ENCOUNTER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Overwhelming Encounter: Creatures you control gain vigilance and trample until end of turn. Roll a d20.
// 1—9 | Creatures you control get +2/+2 until end of turn.
// 10—19 | Put two +1/+1 counters on each creature you control.
// 20 | Put four +1/+1 counters on each creature you control.
pub fn card() -> CardDefinition {
    let team = || Objects::Matching(creatures_you_control());
    CardDefinition::sorcery(
        OVERWHELMING_ENCOUNTER,
        "Overwhelming Encounter",
        "{3}{G}{G}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::gain_keyword(team(), Keyword::Vigilance),
            Effect::gain_keyword(team(), Keyword::Trample),
            // Rules 706.1 / 706.3a.
            Effect::roll_die(
                20,
                vec![
                    (1, 9, pump_team(2, 2)),
                    (10, 19, plus_one(team(), 2)),
                    (20, 20, plus_one(team(), 4)),
                ],
            ),
        ]),
    )
}
