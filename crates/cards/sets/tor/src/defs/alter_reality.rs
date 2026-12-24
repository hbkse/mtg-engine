use crate::ids::ALTER_REALITY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, TextWordKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Alter Reality: Change the text of target spell or permanent by replacing all instances of one color word with another. (This effect lasts indefinitely.)
// Flashback {1}{U} (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ALTER_REALITY, "Alter Reality", "{1}{U}")
        // Rules 612.1 / 612.2.
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::in_zone(FilterZone::Any)
                    .any_of(vec![ObjectFilter::permanent(), ObjectFilter::spell()]),
            )],
            Effect::change_text_words(Objects::Target(0), Some(TextWordKind::Color)),
        )
        .with_ability(Ability::flashback("{1}{U}"))
}
