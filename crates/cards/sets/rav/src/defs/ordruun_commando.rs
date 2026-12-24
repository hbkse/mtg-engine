use crate::helpers::*;
use crate::ids::ORDRUUN_COMMANDO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageShield, DamageTo};
use mtg_engine_core::target::ObjectFilter;

// Ordruun Commando: {W}: Prevent the next 1 damage that would be dealt to this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORDRUUN_COMMANDO,
        "Ordruun Commando",
        "{3}{R}",
        &["Minotaur", "Soldier"],
        4,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}")],
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next(Amount::Fixed(1))
                .effect(),
        )
        .with_text(
            "{W}: Prevent the next 1 damage that would be dealt to this creature this turn.",
        ),
    )
}
