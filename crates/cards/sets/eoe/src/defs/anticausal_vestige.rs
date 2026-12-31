use crate::helpers::*;
use crate::ids::ANTICAUSAL_VESTIGE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;

// Anticausal Vestige: When this creature leaves the battlefield, draw a card, then you may put a permanent card with mana value less than or equal to the number of lands you control from your hand onto the battlefield tapped.
// Warp {4} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANTICAUSAL_VESTIGE,
        "Anticausal Vestige",
        "{6}",
        &["Eldrazi"],
        7,
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_leaves(),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .any_type(&CardType::PERMANENT_TYPES)
                        .max_mana_value_amount(count(
                            ObjectFilter::permanent()
                                .with_type(CardType::Land)
                                .you_control(),
                        )),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("When this creature leaves the battlefield, draw a card, then you may put a permanent card with mana value less than or equal to the number of lands you control from your hand onto the battlefield tapped."),
    )
    .with_ability(Ability::warp("{4}"))
}
