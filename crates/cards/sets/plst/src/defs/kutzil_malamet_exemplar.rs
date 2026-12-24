use crate::helpers::*;
use crate::ids::KUTZIL_MALAMET_EXEMPLAR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Kutzil, Malamet Exemplar: Your opponents can't cast spells during your turn.
// Whenever one or more creatures you control each with power greater than its base power deals combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUTZIL_MALAMET_EXEMPLAR,
        "Kutzil, Malamet Exemplar",
        "{1}{G}{W}",
        &["Cat", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(self_static(
        Condition::YourTurn,
        StaticAbility::CantCast {
            spells: ObjectFilter::spell(),
            casters: Who::Opponent,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::player_dealt_damage(Who::Any, Some(true))
                    .source(creatures_you_control().power_above_base()),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever one or more creatures you control each with power greater than its base power deals combat damage to a player, draw a card."),
    )
}
