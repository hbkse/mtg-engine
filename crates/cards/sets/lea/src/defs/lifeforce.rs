use crate::helpers::*;
use crate::ids::LIFEFORCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Lifeforce: {G}{G}: Counter target black spell.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LIFEFORCE, "Lifeforce", "{G}{G}").with_ability(
        Ability::activated(
            vec![mana("{G}{G}")],
            vec![TargetSpec::object(
                ObjectFilter::spell().color(Color::Black),
            )],
            Effect::Counter {
                target: Objects::Target(0),
                exile_instead: None,
            },
        )
        .with_text("{G}{G}: Counter target black spell."),
    )
}
