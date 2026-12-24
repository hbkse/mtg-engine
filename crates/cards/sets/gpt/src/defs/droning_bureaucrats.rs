use crate::helpers::*;
use crate::ids::DRONING_BUREAUCRATS;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::target::ObjectFilter;

// Droning Bureaucrats: {X}, {T}: Each creature with mana value X can't attack or block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DRONING_BUREAUCRATS,
        "Droning Bureaucrats",
        "{3}{W}",
        &["Human", "Advisor"],
        1,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{X}"), Cost::Tap],
            vec![],
            // Rule 611.2c: a rules change, so creatures that arrive later
            // with mana value X are covered too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().mana_value_amount(Amount::X),
                restriction: Restriction::CantAttackOrBlock,
            })]),
        )
        .with_text("{X}, {T}: Each creature with mana value X can't attack or block this turn."),
    )
}
