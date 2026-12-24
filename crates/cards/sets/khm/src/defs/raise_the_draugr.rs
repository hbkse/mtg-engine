use crate::helpers::*;
use crate::ids::RAISE_THE_DRAUGR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{SharedQuality, TargetSpec, Together};

// Raise the Draugr: Choose one —
// • Return target creature card from your graveyard to your hand.
// • Return two target creature cards that share a creature type from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAISE_THE_DRAUGR, "Raise the Draugr", "{1}{B}").modal(vec![
        (
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
        (
            // Rule 601.2c: one instance of "target" taking two cards that
            // share a creature type (205.3m).
            vec![
                TargetSpec::object(creature_card_in_your_graveyard())
                    .together(Together::Share(SharedQuality::CreatureType)),
                TargetSpec::object(creature_card_in_your_graveyard()),
            ],
            Effect::ReturnToHand(Objects::EachTarget),
        ),
    ])
}
