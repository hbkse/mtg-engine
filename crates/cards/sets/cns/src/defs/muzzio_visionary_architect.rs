use crate::helpers::*;
use crate::ids::MUZZIO_VISIONARY_ARCHITECT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Muzzio, Visionary Architect: {3}{U}, {T}: Look at the top X cards of your library, where X is the greatest mana value among artifacts you control. You may put an artifact card from among them onto the battlefield. Put the rest on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUZZIO_VISIONARY_ARCHITECT,
        "Muzzio, Visionary Architect",
        "{1}{U}{U}",
        &["Human", "Artificer"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}"), Cost::Tap],
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                // X is computed as it resolves (rule 608.2h).
                from: CardSource::TopOfLibraryAmount(Amount::Aggregate {
                    over: Objects::Matching(artifact().you_control()),
                    what: Aggregate::GreatestManaValue,
                }),
                filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::BottomOfLibraryAnyOrder,
                together: vec![],
            },
        )
        .with_text("{3}{U}, {T}: Look at the top X cards of your library, where X is the greatest mana value among artifacts you control. You may put an artifact card from among them onto the battlefield. Put the rest on the bottom of your library in any order."),
    )
}
