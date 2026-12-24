use crate::helpers::*;
use crate::ids::URBORG_PHANTOM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Urborg Phantom: This creature can't block.
// {U}: Prevent all combat damage that would be dealt to and dealt by this creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        URBORG_PHANTOM,
        "Urborg Phantom",
        "{2}{B}",
        &["Spirit", "Minion"],
        3,
        1,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::seq(vec![
                DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                    .combat()
                    .effect(),
                DamageShield::dealt_by(Objects::This).combat().effect(),
            ]),
        )
        .with_text("{U}: Prevent all combat damage that would be dealt to and dealt by this creature this turn."),
    )
}
