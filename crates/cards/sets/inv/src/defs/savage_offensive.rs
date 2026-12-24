use crate::helpers::*;
use crate::ids::SAVAGE_OFFENSIVE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Savage Offensive: Kicker {G}
// Creatures you control gain first strike until end of turn. If this spell was kicked, they get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SAVAGE_OFFENSIVE, "Savage Offensive", "{1}{R}")
        .with_ability(Ability::kicker("{G}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(
                    Objects::Matching(creatures_you_control()),
                    Keyword::FirstStrike,
                ),
                Effect::when(Condition::Kicked, pump_team(1, 1)),
            ]),
        )
}
