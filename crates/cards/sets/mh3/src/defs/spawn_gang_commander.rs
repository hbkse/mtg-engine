use crate::helpers::*;
use crate::ids::SPAWN_GANG_COMMANDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spawn-Gang Commander: Devoid (This card has no color.)
// When you cast this spell, create three 0/1 colorless Eldrazi Spawn creature tokens with "Sacrifice this token: Add {C}."
// {1}{C}, Sacrifice an Eldrazi: This creature deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPAWN_GANG_COMMANDER,
        "Spawn-Gang Commander",
        "{3}{R}{R}",
        &["Eldrazi", "Goblin"],
        2,
        2,
    )
    .devoid()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast_this_spell(),
            vec![],
            Effect::create_tokens(token("mh3", token_ids::ELDRAZI_SPAWN), 3),
        )
        .with_text("When you cast this spell, create three 0/1 colorless Eldrazi Spawn creature tokens with \"Sacrifice this token: Add {C}.\""),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}{C}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Eldrazi")),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{1}{C}, Sacrifice an Eldrazi: This creature deals 2 damage to any target."),
    )
}
