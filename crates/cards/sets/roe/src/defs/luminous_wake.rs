use crate::ids::LUMINOUS_WAKE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Luminous Wake: Enchant creature
// Whenever enchanted creature attacks or blocks, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        LUMINOUS_WAKE,
        "Luminous Wake",
        "{2}{W}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::attacks(ObjectFilter::attached()),
                Trigger::Blocks {
                    what: ObjectFilter::attached(),
                    each_creature: false,
                    blocked: None,
                },
            ]),
            vec![],
            Effect::gain_life(4),
        )
        .with_text("Whenever enchanted creature attacks or blocks, you gain 4 life."),
    )
}
