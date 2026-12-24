use crate::helpers::*;
use crate::ids::GRUUL_GUILDMAGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gruul Guildmage: ({R/G} can be paid with either {R} or {G}.)
// {3}{R}, Sacrifice a land: This creature deals 2 damage to target player or planeswalker.
// {3}{G}: Target creature gets +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRUUL_GUILDMAGE,
        "Gruul Guildmage",
        "{R/G}{R/G}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{3}{R}"),
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
            ],
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(2, 0),
        )
        .with_text("{3}{R}, Sacrifice a land: This creature deals 2 damage to target player or planeswalker."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![TargetSpec::creature()],
            Effect::pump(0, 2, 2),
        )
        .with_text("{3}{G}: Target creature gets +2/+2 until end of turn."),
    )
}
