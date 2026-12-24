use crate::helpers::*;
use crate::ids::WAKE_THE_DEAD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wake the Dead: Cast this spell only during combat on an opponent's turn.
// Return X target creature cards from your graveyard to the battlefield. Sacrifice those creatures at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WAKE_THE_DEAD, "Wake the Dead", "{X}{B}{B}")
        .with_ability(Ability::CastOnly(Condition::All(vec![
            Condition::Not(Box::new(Condition::YourTurn)),
            Condition::DuringCombat {
                before_blockers: false,
            },
        ])))
        .spell(
            vec![TargetSpec::object(creature_card_in_your_graveyard()).exactly(Amount::X)],
            Effect::seq(vec![
                Effect::put_onto_battlefield(Objects::EachTarget).named("returned"),
                at_next_end_step(Effect::sacrifice(Objects::named("returned"))),
            ]),
        )
}
