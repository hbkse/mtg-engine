use crate::ids::SLEIGHT_OF_MIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, TextWordKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sleight of Mind: Change the text of target spell or permanent by replacing all instances of one color word with another. (For example, you may change "target black spell" to "target blue spell." This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLEIGHT_OF_MIND, "Sleight of Mind", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::permanent(), ObjectFilter::spell()]),
        )],
        // Rules 612.1 / 612.2.
        Effect::change_text_words(Objects::Target(0), Some(TextWordKind::Color)),
    )
}
