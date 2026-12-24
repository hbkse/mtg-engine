use crate::helpers::*;
use crate::ids::OATH_OF_LIEGES;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Oath of Lieges: At the beginning of each player's upkeep, that player chooses target player who controls more lands than they do and is their opponent. The first player may search their library for a basic land card, put that card onto the battlefield, then shuffle.
pub fn card() -> CardDefinition {
    let lands = |whose| {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .controlled_by(whose),
        )
    };
    CardDefinition::enchantment(OATH_OF_LIEGES, "Oath of Lieges", "{1}{W}").with_ability(oath(
        "At the beginning of each player's upkeep, that player chooses target player who controls more lands than they do and is their opponent. The first player may search their library for a basic land card, put that card onto the battlefield, then shuffle.",
        lands(ControllerFilter::ThatPlayer),
        lands(ControllerFilter::ActivePlayer),
        Effect::Optional {
            effect: Box::new(Effect::ChooseCards {
                chooser: PlayerRef::Triggering,
                from: CardSource::LibraryOf(PlayerRef::Triggering),
                filter: ObjectFilter::card_in_library()
                    .with_type(CardType::Land)
                    .supertype(Supertype::Basic),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            }),
        },
    ))
}
