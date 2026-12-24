use crate::helpers::*;
use crate::ids::JACE_ARCANE_STRATEGIST;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jace, Arcane Strategist: Whenever you draw your second card each turn, put a +1/+1 counter on target creature you control.
// +1: Draw a card.
// −7: Creatures you control can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        JACE_ARCANE_STRATEGIST,
        "Jace, Arcane Strategist",
        "{4}{U}{U}",
        "Jace",
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::object(creatures_you_control())],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text("Whenever you draw your second card each turn, put a +1/+1 counter on target creature you control."),
    )
    .with_ability(
        Ability::loyalty(1, vec![], Effect::draw(1)).with_text("+1: Draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            // Rule 611.2c: not a characteristic, so it also covers
            // creatures you control later this turn.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature().you_control(),
                restriction: Restriction::CantBeBlocked,
            })]),
        )
        .with_text("−7: Creatures you control can't be blocked this turn."),
    )
}
