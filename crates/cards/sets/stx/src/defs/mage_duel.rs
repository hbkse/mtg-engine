use crate::helpers::*;
use crate::ids::MAGE_DUEL;
use mtg_engine_core::ability::{Ability, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::TargetSpec;

// Mage Duel: This spell costs {2} less to cast if you've cast another instant or sorcery spell this turn.
// Target creature you control gets +1/+2 until end of turn. Then it fights target creature you don't control. (Each deals damage equal to its power to the other.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MAGE_DUEL, "Mage Duel", "{2}{G}")
        // The spell being cast hasn't been cast yet when costs are
        // determined (601.2f comes before 601.2i), so this is "another".
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                instant_or_sorcery_spell(),
            ))),
        })
        .spell(
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(opponents_creature()),
            ],
            Effect::seq(vec![
                Effect::pump(0, 1, 2),
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ]),
        )
}
