use crate::ids::SCARAB_FEAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scarab Feast: Exile up to three target cards from a single graveyard.
// Cycling {B} ({B}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SCARAB_FEAST, "Scarab Feast", "{B}")
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::card_in_graveyard()).optional(),
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .same_zone_as(0),
                TargetSpec::object(ObjectFilter::card_in_graveyard())
                    .optional()
                    .same_zone_as(0),
            ],
            Effect::exile(Objects::EachTarget),
        )
        .with_ability(Ability::cycling("{B}"))
}
