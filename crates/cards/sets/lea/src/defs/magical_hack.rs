use crate::ids::MAGICAL_HACK;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, TextWordKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Magical Hack: Change the text of target spell or permanent by replacing all instances of one basic land type with another. (For example, you may change "swampwalk" to "plainswalk." This effect lasts indefinitely.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(MAGICAL_HACK, "Magical Hack", "{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::permanent(), ObjectFilter::spell()]),
        )],
        // Rules 612.1 / 612.2.
        Effect::change_text_words(Objects::Target(0), Some(TextWordKind::BasicLandType)),
    )
}
