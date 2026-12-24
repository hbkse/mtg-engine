use crate::ids::DOOMSKAR_WARRIOR;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Doomskar Warrior: Backup 1
// Trample
// Whenever this creature deals combat damage to a player or battle, look at that many cards from the top of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DOOMSKAR_WARRIOR,
        "Doomskar Warrior",
        "{2}{G}{G}",
        &["Human", "Warrior"],
        4,
        3,
    )
    .with_backup(
        1,
        vec![
            Ability::Keyword(Trample),
            Ability::triggered(
                Trigger::deals_combat_damage_to_player_or_battle(ObjectFilter::attached_self()),
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::EventAmount),
                    filter: ObjectFilter::card_in_library()
                        .any_type(&[CardType::Creature, CardType::Land]),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Whenever this creature deals combat damage to a player or battle, look at that many cards from the top of your library. You may reveal a creature or land card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        ],
    )
}
