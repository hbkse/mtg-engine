use crate::helpers::*;
use crate::ids::RAG_DEALER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Rag Dealer: {2}{B}, {T}: Exile up to three target cards from a single graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAG_DEALER, "Rag Dealer", "{B}", &["Human", "Rogue"], 1, 1)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::Tap],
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
            .with_text("{2}{B}, {T}: Exile up to three target cards from a single graveyard."),
        )
}
