use crate::helpers::*;
use crate::ids::BODY_OF_KNOWLEDGE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Body of Knowledge: Body of Knowledge's power and toughness are each equal to the number of cards in your hand.
// You have no maximum hand size.
// Whenever this creature is dealt damage, draw that many cards.
pub fn card() -> CardDefinition {
    let cards = || count(ObjectFilter::card_in_hand().you_control());
    CardDefinition::creature(
        BODY_OF_KNOWLEDGE,
        "Body of Knowledge",
        "{3}{U}{U}",
        &["Avatar"],
        0,
        0,
    )
    .star_pt(true, true)
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: cards(),
            toughness: cards(),
        },
    ))
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever this creature is dealt damage, draw that many cards."),
    )
}
