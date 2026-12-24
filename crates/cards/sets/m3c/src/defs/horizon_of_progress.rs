use crate::helpers::*;
use crate::ids::HORIZON_OF_PROGRESS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, ManaProduce, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Horizon of Progress: {T}, Pay 1 life: Add one mana of any type that a land you control could produce.
// {3}, {T}: You may put a land card from your hand onto the battlefield tapped.
// {1}, {T}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(HORIZON_OF_PROGRESS, "Horizon of Progress")
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::PayLife(1)],
            Effect::produce(ManaProduce::could_produce(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .you_control(),
                false,
            )),
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Controller),
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Land),
                    min: 0,
                    max: 1,
                    destination: CardDestination::BattlefieldTapped,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text(
                "{3}, {T}: You may put a land card from your hand onto the battlefield tapped.",
            ),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                Effect::draw(1),
            )
            .with_text("{1}, {T}, Sacrifice this land: Draw a card."),
        )
}
