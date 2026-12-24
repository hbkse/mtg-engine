use crate::helpers::*;
use crate::ids::VULSHOK_REPLICA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vulshok Replica: {1}{R}, Sacrifice this creature: It deals 3 damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VULSHOK_REPLICA,
        "Vulshok Replica",
        "{3}",
        &["Berserker"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{1}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::player_or_planeswalker()],
            // Rule 608.2h: the damage is dealt by it as it last existed.
            Effect::damage(3, 0),
        )
        .with_text(
            "{1}{R}, Sacrifice this creature: It deals 3 damage to target player or planeswalker.",
        ),
    )
}
