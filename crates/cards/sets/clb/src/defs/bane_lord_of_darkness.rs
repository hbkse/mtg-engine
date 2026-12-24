use crate::helpers::*;
use crate::ids::BANE_LORD_OF_DARKNESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bane, Lord of Darkness: As long as your life total is less than or equal to half your starting life total, Bane has indestructible.
// Whenever another nontoken creature you control dies, target opponent may have you draw a card. If they don't, you may put a creature card with equal or lesser toughness from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BANE_LORD_OF_DARKNESS, "Bane, Lord of Darkness", "{1}{W}{U}{B}", &["God"], 5, 2)
        .legendary()
        .with_ability(indestructible_at_half_life())
        .with_ability(
            // Rule 608.2d: the opponent makes the choice as it resolves.
            Ability::triggered(
                Trigger::dies(creatures_you_control().other().token(false)),
                vec![TargetSpec::opponent()],
                Effect::ChosenBy {
                    chooser: PlayerRef::Target(0),
                    effect: Box::new(Effect::ChoiceOf(vec![
                        Effect::draw(1),
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandOf(PlayerRef::Controller),
                            filter: ObjectFilter::card_in_hand()
                                .with_type(CardType::Creature)
                                .max_toughness_amount(Amount::Quantity {
                                    of: Objects::Triggering,
                                    what: Quantity::Toughness,
                                }),
                            min: 0,
                            max: 1,
                            destination: CardDestination::Battlefield,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ])),
                },
            )
            .with_text("Whenever another nontoken creature you control dies, target opponent may have you draw a card. If they don't, you may put a creature card with equal or lesser toughness from your hand onto the battlefield."),
        )
}
