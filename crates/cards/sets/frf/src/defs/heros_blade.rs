use crate::helpers::*;
use crate::ids::HEROS_BLADE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hero's Blade: Equipped creature gets +3/+2.
// Whenever a legendary creature you control enters, you may attach this Equipment to it.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(HEROS_BLADE, "Hero's Blade", "{2}", "{4}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 2))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control().supertype(Supertype::Legendary)),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::Attach { what: Objects::This, to: Objects::Triggering }),
                },
            )
            .with_text("Whenever a legendary creature you control enters, you may attach this Equipment to it."),
        )
}
