use crate::helpers::*;
use crate::ids::REAP_AND_SOW;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Reap and Sow: Choose one —
// • Destroy target land.
// • Search your library for a land card, put that card onto the battlefield, then shuffle.
// Entwine {1}{G} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(REAP_AND_SOW, "Reap and Sow", "{3}{G}")
        .with_ability(Ability::entwine("{1}{G}"))
        .modal(vec![
            (
                vec![TargetSpec::object(land())],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![],
                Effect::search_library(
                    ObjectFilter::card_in_library().with_type(CardType::Land),
                    1,
                    CardDestination::Battlefield,
                ),
            ),
        ])
}
