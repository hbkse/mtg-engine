use crate::helpers::*;
use crate::ids::INGRIS_STINGERQUILL;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};

// Ingris Stingerquill: Flying Whenever a creature you control attacks, that creature deals 1 damage to each opponent. {4}: Create a 2/2 colorless Wizard Soldier creature token named Cadet. Then creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INGRIS_STINGERQUILL,
        "Ingris Stingerquill",
        "{B}{R}{R}",
        &["Elder", "Sphinx"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::attacks(creatures_you_control()),
            vec![],
            Effect::DealDamage {
                from: Objects::Triggering,
                to: DamageTo::Players(PlayerRef::EachOpponent),
                amount: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature you control attacks, that creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}")],
            vec![],
            Effect::seq(vec![
                create_cadet(),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
            ]),
        )
        .with_text("{4}: Create a 2/2 colorless Wizard Soldier creature token named Cadet. Then creatures you control gain haste until end of turn."),
    )
}
