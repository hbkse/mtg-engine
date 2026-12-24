use crate::helpers::*;
use crate::ids::EBONY_CHARM;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ebony Charm: Choose one —
// • Target opponent loses 1 life and you gain 1 life.
// • Exile up to three target cards from a single graveyard.
// • Target creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EBONY_CHARM, "Ebony Charm", "{B}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        ),
        (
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
        ),
        (
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Fear),
        ),
    ])
}
