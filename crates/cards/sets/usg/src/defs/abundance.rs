use crate::ids::ABUNDANCE;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Abundance: If you would draw a card, you may instead choose land or nonland and reveal cards from the top of your library until you reveal a card of the chosen kind. Put that card into your hand and put all other cards revealed this way on the bottom of your library in any order.
pub fn card() -> CardDefinition {
    let reveal_until = |filter: ObjectFilter| Effect::RevealUntil {
        player: PlayerRef::Controller,
        filter,
        destination: CardDestination::Hand,
        rest: RestDestination::BottomOfLibraryAnyOrder,
        count: None,
        choose: None,
    };
    let lands = ObjectFilter::card_in_library().with_type(CardType::Land);
    let nonlands = ObjectFilter::card_in_library().not_type(CardType::Land);
    CardDefinition::enchantment(ABUNDANCE, "Abundance", "{2}{G}{G}").with_ability(Ability::Static(
        StaticAbility::Replace {
            event: ProposedEvent::Draw {
                who: Who::You,
                condition: None,
                already_drawn: 0,
            },
            instead: Instead::Optional(Box::new(Instead::Effect(Box::new(Effect::ChoiceOf(
                vec![
                    reveal_until(lands).worded("Land"),
                    reveal_until(nonlands).worded("Nonland"),
                ],
            ))))),
        },
    ))
}
