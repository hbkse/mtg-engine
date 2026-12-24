use crate::ids::AQUEOUS_FORM;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Aqueous Form: Enchant creature
// Enchanted creature can't be blocked.
// Whenever enchanted creature attacks, scry 1. (Look at the top card of your library. You may put that card on the bottom.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(AQUEOUS_FORM, "Aqueous Form", "{U}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::scry(1),
            )
            .with_text("Whenever enchanted creature attacks, scry 1. (Look at the top card of your library. You may put that card on the bottom.)"),
        )
}
