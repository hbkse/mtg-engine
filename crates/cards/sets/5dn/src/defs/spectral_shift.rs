use crate::ids::SPECTRAL_SHIFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::TextWordKind;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Spectral Shift: Choose one —
// • Change the text of target spell or permanent by replacing all instances of one basic land type with another. (This effect lasts indefinitely.)
// • Change the text of target spell or permanent by replacing all instances of one color word with another. (This effect lasts indefinitely.)
// Entwine {2} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    let spell_or_permanent = || {
        TargetSpec::object(
            ObjectFilter::in_zone(FilterZone::Any)
                .any_of(vec![ObjectFilter::permanent(), ObjectFilter::spell()]),
        )
    };
    CardDefinition::instant(SPECTRAL_SHIFT, "Spectral Shift", "{1}{U}")
        .with_ability(Ability::entwine("{2}"))
        .modal(vec![
            // Rules 612.1 / 612.2.
            (
                vec![spell_or_permanent()],
                Effect::change_text_words(Objects::Target(0), Some(TextWordKind::BasicLandType)),
            ),
            (
                vec![spell_or_permanent()],
                Effect::change_text_words(Objects::Target(0), Some(TextWordKind::Color)),
            ),
        ])
}
