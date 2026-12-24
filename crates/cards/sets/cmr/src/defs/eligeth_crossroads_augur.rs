use crate::ids::ELIGETH_CROSSROADS_AUGUR;
use mtg_engine_core::ability::{Ability, Instead, Keyword, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Eligeth, Crossroads Augur: Flying
// If you would scry a number of cards, draw that many cards instead.
// Partner (You can have two commanders if both have partner.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELIGETH_CROSSROADS_AUGUR,
        "Eligeth, Crossroads Augur",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Partner])
    .with_ability(Ability::Static(StaticAbility::Replace {
        event: ProposedEvent::Scry { who: Who::You },
        instead: Instead::Effect(Box::new(Effect::DrawCards {
            player: PlayerRef::Controller,
            count: Amount::EventAmount,
        })),
    }))
}
