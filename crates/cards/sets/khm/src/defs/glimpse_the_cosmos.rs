use crate::helpers::*;
use crate::ids::GLIMPSE_THE_COSMOS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::action::AlternativeCost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Glimpse the Cosmos: Look at the top three cards of your library. Put one of them into your hand and the rest on the bottom of your library in any order.
// As long as you control a Giant, you may cast this card from your graveyard by paying {U} rather than paying its mana cost. If you cast this card this way and it would be put into your graveyard, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GLIMPSE_THE_COSMOS, "Glimpse the Cosmos", "{1}{U}")
        .spell(
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(3),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        // Rule 601.3: cast from the graveyard, only with the alternative cost.
        .with_ability(Ability::CastFromGraveyardUsing(AlternativeCost::Printed))
        .with_ability(Ability::AlternativeCost {
            cost: cost("{U}"),
            condition: Some(Condition::All(vec![
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::card_in_graveyard(),
                },
                you_control_one(ObjectFilter::permanent().subtype("Giant")),
            ])),
            additional: vec![],
            spend_only_mana_from: None,
        })
        // Rule 614.1a: only for the spell cast from the graveyard.
        .with_ability(Ability::as_long_as(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::spell()
                    .cast_from(FilterZone::Graveyard)
                    // Ruling: not when cast from the graveyard under some
                    // other permission.
                    .alternative_cost_paid(AlternativeCost::Printed),
            },
            StaticAbility::Replace {
                event: mtg_engine_core::ability::ProposedEvent::PutIntoGraveyard {
                    what: ObjectFilter::spell().this(),
                },
                instead: mtg_engine_core::ability::Instead::Exile,
            },
        ))
}
