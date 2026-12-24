use crate::helpers::*;
use crate::ids::GALLIFREY_STANDS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Gallifrey Stands: When Gallifrey Stands enters, return all Doctor cards from your graveyard to your hand.
// At the beginning of your upkeep, you may put a Doctor creature card from your hand onto the battlefield. Then if you control thirteen or more Doctors, you win the game.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(GALLIFREY_STANDS, "Gallifrey Stands", "{4}{W}{U}")
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::ReturnToHand(Objects::Matching(
                ObjectFilter::card_in_graveyard()
                    .subtype("Doctor")
                    .you_own(),
            )))
            .with_text("When Gallifrey Stands enters, return all Doctor cards from your graveyard to your hand."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: ObjectFilter::card_in_hand()
                            .with_type(CardType::Creature)
                            .subtype("Doctor")
                            .you_own(),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                    Effect::when(
                        control_at_least(ObjectFilter::permanent().subtype("Doctor"), 13),
                        Effect::WinGame {
                            player: PlayerRef::Controller,
                        },
                    ),
                ]),
            )
            .with_text("At the beginning of your upkeep, you may put a Doctor creature card from your hand onto the battlefield. Then if you control thirteen or more Doctors, you win the game."),
        )
}
