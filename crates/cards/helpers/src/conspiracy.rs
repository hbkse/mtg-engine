//! Builders the Conspiracy sets' cards share.

use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

use crate::count;

/// "Parley — Each player reveals the top card of their library. For each
/// nonland card revealed this way, [`then`, given their number]. Then each
/// player draws a card." (rules 207.2c, 701.20a)
pub fn parley(then: impl FnOnce(Amount) -> Effect) -> Effect {
    let nonland = ObjectFilter::in_zone(FilterZone::Library)
        .for_any_player()
        .among(Objects::named("revealed"))
        .not_type(CardType::Land);
    Effect::seq(vec![
        Effect::call(
            "revealed",
            Objects::TopOfLibrary {
                of: PlayerRef::EachPlayer,
                count: Box::new(Amount::Fixed(1)),
            },
        ),
        Effect::Reveal(Objects::named("revealed")),
        then(count(nonland)),
        Effect::DrawCards {
            player: PlayerRef::EachPlayer,
            count: Amount::Fixed(1),
        },
    ])
}

/// The abilities that function only as cards are drafted (rule 905.2), or
/// only read what was noted then: our games don't begin with a draft, so
/// they do nothing, but the card has them.
pub fn refers_to_the_draft() -> Ability {
    Ability::Static(StaticAbility::RefersToTheDraft)
}

/// "A card with a name you noted for cards named [this]", with no name noted
/// (our games don't begin with a draft): no card.
pub fn no_card_noted() -> ObjectFilter {
    ObjectFilter::in_zone(FilterZone::Any).with(Predicate::ObjectIn(vec![]))
}
