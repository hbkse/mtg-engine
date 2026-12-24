use crate::helpers::*;
use crate::ids::BEHIND_THE_SCENES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Behind the Scenes: Creatures you control have skulk. (They can't be blocked by creatures with greater power.)
// {4}{W}: Creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BEHIND_THE_SCENES, "Behind the Scenes", "{2}{B}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::skulk()),
        }))
        .with_ability(
            Ability::activated(vec![mana("{4}{W}")], vec![], pump_team(1, 1))
                .with_text("{4}{W}: Creatures you control get +1/+1 until end of turn."),
        )
}
