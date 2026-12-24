use crate::helpers::*;
use crate::ids::CONSULT_THE_STAR_CHARTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Consult the Star Charts: Kicker {1}{U} (You may pay an additional {1}{U} as you cast this spell.)
// Look at the top X cards of your library, where X is the number of lands you control. Put one of those cards into your hand. If this spell was kicked, put two of those cards into your hand instead. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    let look = |n: u32| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::TopOfLibraryAmount(count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )),
        filter: ObjectFilter::card_in_library(),
        min: n,
        max: n,
        destination: CardDestination::Hand,
        rest: RestDestination::BottomOfLibraryRandomOrder,
        together: vec![],
    };
    CardDefinition::instant(CONSULT_THE_STAR_CHARTS, "Consult the Star Charts", "{1}{U}")
        .with_ability(Ability::Kicker(cost("{1}{U}")))
        .spell(vec![], Effect::if_else(Condition::Kicked, look(2), look(1)))
}
