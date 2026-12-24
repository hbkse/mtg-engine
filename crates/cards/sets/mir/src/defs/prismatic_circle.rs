use crate::helpers::*;
use crate::ids::PRISMATIC_CIRCLE;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Prismatic Circle: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// As this enchantment enters, choose a color.
// {1}: The next time a source of your choice of the chosen color would deal damage to you this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PRISMATIC_CIRCLE, "Prismatic Circle", "{2}{W}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(
            Ability::activated(
                vec![mana("{1}")],
                vec![],
                Effect::prevent_next_from_chosen_source(
                    ObjectFilter::permanent().chosen_color(),
                    None,
                ),
            )
            .with_text("{1}: The next time a source of your choice of the chosen color would deal damage to you this turn, prevent that damage."),
        )
}
