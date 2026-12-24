use crate::ids::FAITHS_FETTERS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Faith's Fetters: Enchant permanent
// When this Aura enters, you gain 4 life.
// Enchanted permanent can't attack or block, and its activated abilities can't be activated unless they're mana abilities.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        FAITHS_FETTERS,
        "Faith's Fetters",
        "{3}{W}",
        ObjectFilter::permanent(),
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(4))
            .with_text("When this Aura enters, you gain 4 life."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached(),
        restriction: Restriction::CantAttackOrBlock,
    }))
    .with_ability(Ability::Static(
        StaticAbility::cant_be_activated(ObjectFilter::attached()).except_mana_abilities(),
    ))
}
