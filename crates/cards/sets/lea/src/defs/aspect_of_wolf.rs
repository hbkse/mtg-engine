use crate::ids::ASPECT_OF_WOLF;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Aspect of Wolf: Enchant creature
// Enchanted creature gets +X/+Y, where X is half the number of Forests you control, rounded down, and Y is half the number of Forests you control, rounded up.
// Rule 107.3p: Y is defined like X, here by the text; 107.1a: the
// text says which way to round.
pub fn card() -> CardDefinition {
    {
        let forests = || mtg_engine_core::effect::Amount::Aggregate {
            over: Objects::Matching(ObjectFilter::permanent().you_control().subtype("Forest")),
            what: mtg_engine_core::effect::Aggregate::Count,
        };
        CardDefinition::aura(
            ASPECT_OF_WOLF,
            "Aspect of Wolf",
            "{1}{G}",
            ObjectFilter::creature(),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: mtg_engine_core::effect::Amount::Half {
                of: Box::new(forests()),
                round_up: false,
            },
            toughness: mtg_engine_core::effect::Amount::Half {
                of: Box::new(forests()),
                round_up: true,
            },
        }))
    }
}
