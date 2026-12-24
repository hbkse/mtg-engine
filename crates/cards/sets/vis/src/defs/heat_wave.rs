use crate::helpers::*;
use crate::ids::HEAT_WAVE;
use mtg_engine_core::ability::{Ability, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::{Color, ManaCost};
use mtg_engine_core::target::ObjectFilter;

// Heat Wave: Cumulative upkeep {R} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Blue creatures can't block creatures you control.
// Nonblue creatures can't block creatures you control unless their controller pays 1 life for each blocking creature they control.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEAT_WAVE, "Heat Wave", "{2}{R}")
        .with_ability(Ability::cumulative_upkeep("{R}"))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: creatures_you_control(),
            restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().color(Color::Blue)),
        }))
        .with_ability(Ability::Static(
            StaticAbility::cost_to_block(
                ObjectFilter::creature().not_color(Color::Blue),
                ManaCost::default(),
            )
            .blocking(creatures_you_control())
            .with_other_costs(vec![Cost::PayLife(1)]),
        ))
}
