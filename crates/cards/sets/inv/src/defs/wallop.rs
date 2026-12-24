use crate::ids::WALLOP;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Wallop: Destroy target blue or black creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WALLOP, "Wallop", "{1}{G}").spell(
        // "Blue or black": one color predicate, at least one of.
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .color(Color::Blue)
                .color(Color::Black)
                .with_keyword(Keyword::Flying),
        )],
        Effect::Destroy(Objects::Target(0)),
    )
}
