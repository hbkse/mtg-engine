use crate::helpers::*;
use crate::ids::TITAN_OF_ETERNAL_FIRE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Titan of Eternal Fire: Each Human creature you control has "{R}, {T}: This creature deals 1 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TITAN_OF_ETERNAL_FIRE,
        "Titan of Eternal Fire",
        "{5}{R}",
        &["Giant"],
        5,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::creature().you_control().subtype("Human"),
        ability: Box::new(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{R}, {T}: This creature deals 1 damage to any target."),
        ),
    }))
}
