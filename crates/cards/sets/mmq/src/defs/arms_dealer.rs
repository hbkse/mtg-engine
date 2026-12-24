use crate::helpers::*;
use crate::ids::ARMS_DEALER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Arms Dealer: {1}{R}, Sacrifice a Goblin: This creature deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMS_DEALER,
        "Arms Dealer",
        "{2}{R}",
        &["Goblin", "Rogue"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Goblin")),
            ],
            vec![TargetSpec::creature()],
            Effect::damage(4, 0),
        )
        .with_text("{1}{R}, Sacrifice a Goblin: This creature deals 4 damage to target creature."),
    )
}
