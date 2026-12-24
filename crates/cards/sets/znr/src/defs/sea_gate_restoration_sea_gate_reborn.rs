use crate::helpers::*;
use crate::ids::SEA_GATE_RESTORATION_SEA_GATE_REBORN;
use mtg_engine_core::ability::{Ability, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Sea Gate Restoration: Draw cards equal to the number of cards in your hand plus one. You have no maximum hand size for the rest of the game.
// // Sea Gate, Reborn: As this land enters, you may pay 3 life. If you don't, it enters tapped.
// {T}: Add {U}.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SEA_GATE_RESTORATION_SEA_GATE_REBORN,
        "Sea Gate Restoration",
        "{4}{U}{U}{U}",
    )
    .spell(
        vec![],
        Effect::seq(vec![
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::Plus(
                    Box::new(count(ObjectFilter::card_in_hand().you_control())),
                    1,
                ),
            },
            Effect::no_maximum_hand_size_for_the_rest_of_the_game(),
        ]),
    )
    .with_modal_back_face(
        CardDefinition::land(SEA_GATE_RESTORATION_SEA_GATE_REBORN, "Sea Gate, Reborn")
            .with_ability(Ability::as_enters_choose(
                EnterChoiceKind::PayLifeOrEnterTapped(3),
            ))
            .with_ability(Ability::tap_for_mana(ManaType::Blue)),
    )
}
