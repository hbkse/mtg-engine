use crate::helpers::*;
use crate::ids::BREAK_THROUGH_THE_LINE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// Break Through the Line: {R}: Target creature with power 2 or less gains haste until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BREAK_THROUGH_THE_LINE, "Break Through the Line", "{1}{R}")
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
                Effect::seq(vec![
                    Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                ]),
            )
            .with_text("{R}: Target creature with power 2 or less gains haste until end of turn and can't be blocked this turn."),
        )
}
