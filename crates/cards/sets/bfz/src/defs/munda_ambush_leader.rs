use crate::helpers::*;
use crate::ids::MUNDA_AMBUSH_LEADER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Munda, Ambush Leader: Haste
// Rally — Whenever Munda or another Ally you control enters, you may look at the top four cards of your library. If you do, reveal any number of Ally cards from among them, then put those cards on top of your library in any order and the rest on the bottom in any order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MUNDA_AMBUSH_LEADER,
        "Munda, Ambush Leader",
        "{2}{R}{W}",
        &["Kor", "Ally"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), another_ally_enters()]),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibrary(4),
                    filter: ObjectFilter::card_in_library().subtype("Ally"),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::TopOfLibrary,
                    rest: RestDestination::BottomOfLibraryAnyOrder,
                    together: vec![],
                }),
            },
        )
        .with_text("Rally — Whenever Munda or another Ally you control enters, you may look at the top four cards of your library. If you do, reveal any number of Ally cards from among them, then put those cards on top of your library in any order and the rest on the bottom in any order."),
    )
}
