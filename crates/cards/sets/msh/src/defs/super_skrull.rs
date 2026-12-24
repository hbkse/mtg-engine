use crate::helpers::*;
use crate::ids::SUPER_SKRULL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Super-Skrull: Flying
// {2}{W}: Create a 0/4 colorless Wall creature token with defender.
// {3}{G}: Super-Skrull gets +4/+4 until end of turn.
// {4}{R}: Super-Skrull deals 4 damage to target creature.
// {5}{U}: Target player draws four cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUPER_SKRULL,
        "Super-Skrull",
        "{1}{B}{B}{B}",
        &["Skrull", "Shapeshifter", "Villain"],
        4,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{2}{W}")],
            vec![],
            Effect::create_tokens(token("msh", token_ids::WALL_0_4_COLORLESS_DEFENDER), 1),
        )
        .with_text("{2}{W}: Create a 0/4 colorless Wall creature token with defender."),
    )
    .with_ability(
        Ability::activated(vec![mana("{3}{G}")], vec![], Effect::pump_self(4, 4))
            .with_text("{3}{G}: Super-Skrull gets +4/+4 until end of turn."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{R}")],
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Fixed(4),
            },
        )
        .with_text("{4}{R}: Super-Skrull deals 4 damage to target creature."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{5}{U}")],
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
        .with_text("{5}{U}: Target player draws four cards."),
    )
}
