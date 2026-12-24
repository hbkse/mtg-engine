use crate::ids::DWINDLE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dwindle: Enchant creature
// Enchanted creature gets -6/-0.
// When enchanted creature blocks, destroy it. (The attacking creature remains blocked.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(DWINDLE, "Dwindle", "{2}{U}", ObjectFilter::creature())
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(-6),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(
            Ability::triggered(
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    blocked: None,
                },
                vec![],
                Effect::Destroy(Objects::Triggering),
            )
            .with_text("When enchanted creature blocks, destroy it."),
        )
}
