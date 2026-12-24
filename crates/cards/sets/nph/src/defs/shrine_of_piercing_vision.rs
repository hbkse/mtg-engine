use crate::helpers::*;
use crate::ids::SHRINE_OF_PIERCING_VISION;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, RestDestination};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Shrine of Piercing Vision: At the beginning of your upkeep and whenever you cast a blue spell, put a charge counter on this artifact.
// {T}, Sacrifice this artifact: Look at the top X cards of your library, where X is the number of charge counters on this artifact. Put one of those cards into your hand and the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SHRINE_OF_PIERCING_VISION, "Shrine of Piercing Vision", "{2}")
        .with_ability(shrine_charge(Color::Blue))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::ChooseCards {
                    chooser: mtg_engine_core::effect::PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(charge_counters()),
                    filter: ObjectFilter::card_in_library(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                },
            )
            .with_text("{T}, Sacrifice this artifact: Look at the top X cards of your library, where X is the number of charge counters on this artifact. Put one of those cards into your hand and the rest on the bottom of your library in any order."),
        )
}
