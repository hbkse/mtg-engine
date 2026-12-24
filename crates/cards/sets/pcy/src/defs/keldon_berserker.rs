use crate::helpers::*;
use crate::ids::KELDON_BERSERKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Keldon Berserker: Whenever this creature attacks, if you control no untapped lands, it gets +3/+0 until end of turn.
pub fn card() -> CardDefinition {
    // "You control no untapped lands."
    let no_untapped_lands = Condition::Not(Box::new(one_exists(
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .tapped(false)
            .you_control(),
    )));
    CardDefinition::creature(
        KELDON_BERSERKER,
        "Keldon Berserker",
        "{3}{R}",
        &["Human", "Soldier", "Berserker"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_attacks(),
            no_untapped_lands,
            vec![],
            Effect::pump_self(3, 0),
        )
        .with_text("Whenever this creature attacks, if you control no untapped lands, it gets +3/+0 until end of turn."),
    )
}
