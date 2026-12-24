use crate::helpers::*;
use crate::ids::CHULANE_TELLER_OF_TALES;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Chulane, Teller of Tales: Vigilance
// Whenever you cast a creature spell, draw a card, then you may put a land card from your hand onto the battlefield.
// {3}, {T}: Return target creature you control to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHULANE_TELLER_OF_TALES,
        "Chulane, Teller of Tales",
        "{2}{G}{W}{U}",
        &["Human", "Druid"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Vigilance])
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Battlefield,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("Whenever you cast a creature spell, draw a card, then you may put a land card from your hand onto the battlefield."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("{3}, {T}: Return target creature you control to its owner's hand."),
    )
}
