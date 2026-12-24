use crate::helpers::*;
use crate::ids::BASRI_DEVOTED_PALADIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Basri, Devoted Paladin: +1: Put a +1/+1 counter on up to one target creature. It gains vigilance until end of turn.
// −1: Whenever a creature attacks this turn, put a +1/+1 counter on it.
// −6: Creatures you control get +2/+2 and gain flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        BASRI_DEVOTED_PALADIN,
        "Basri, Devoted Paladin",
        "{4}{W}{W}",
        "Basri",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                plus_one_counter_on(Objects::Target(0)),
                Effect::gain_keyword(Objects::Target(0), Keyword::Vigilance),
            ]),
        )
        .with_text("+1: Put a +1/+1 counter on up to one target creature. It gains vigilance until end of turn."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            // Rule 603.7b.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(ObjectFilter::creature()))),
                plus_one_counter_on(Objects::Triggering),
            ),
        )
        .with_text("−1: Whenever a creature attacks this turn, put a +1/+1 counter on it."),
    )
    .with_ability(
        Ability::loyalty(
            -6,
            vec![],
            Effect::seq(vec![
                pump_team(2, 2),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Keyword::Flying),
            ]),
        )
        .with_text("−6: Creatures you control get +2/+2 and gain flying until end of turn."),
    )
}
