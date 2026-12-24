use crate::ids::GLAMERDYE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, TextWordKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Glamerdye: Change the text of target spell or permanent by replacing all instances of one color word with another.
// Retrace (You may cast this card from your graveyard by discarding a land card in addition to paying its other costs.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(GLAMERDYE, "Glamerdye", "{1}{U}")
        .with_ability(Ability::retrace())
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::permanent(), ObjectFilter::spell()]),
            )],
            // Rules 612.1 / 612.2.
            Effect::change_text_words(Objects::Target(0), Some(TextWordKind::Color)),
        )
}
