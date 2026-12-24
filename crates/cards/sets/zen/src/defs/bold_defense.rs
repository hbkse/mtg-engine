use crate::helpers::*;
use crate::ids::BOLD_DEFENSE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Bold Defense: Kicker {3}{W} (You may pay an additional {3}{W} as you cast this spell.)
// Creatures you control get +1/+1 until end of turn. If this spell was kicked, instead creatures you control get +2/+2 and gain first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BOLD_DEFENSE, "Bold Defense", "{2}{W}")
        .with_ability(Ability::kicker("{3}{W}"))
        .spell(
            vec![],
            Effect::if_else(
                Condition::Kicked,
                Effect::seq(vec![
                    pump_team(2, 2),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::FirstStrike,
                    ),
                ]),
                pump_team(1, 1),
            ),
        )
}
