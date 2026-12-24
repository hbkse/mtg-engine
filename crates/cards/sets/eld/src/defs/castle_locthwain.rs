use crate::helpers::*;
use crate::ids::CASTLE_LOCTHWAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType::Black;
use mtg_engine_core::target::ObjectFilter;

// Castle Locthwain: This land enters tapped unless you control a Swamp.
// {T}: Add {B}.
// {1}{B}{B}, {T}: Draw a card, then you lose life equal to the number of cards in your hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(CASTLE_LOCTHWAIN, "Castle Locthwain")
        .with_ability(enters_tapped_unless(you_control_one(
            ObjectFilter::permanent().subtype("Swamp"),
        )))
        .with_ability(Ability::tap_for_mana(Black))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}{B}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::LoseLife {
                        player: PlayerRef::Controller,
                        amount: count(ObjectFilter::card_in_hand().you_control()),
                    },
                ]),
            )
            .with_text("{1}{B}{B}, {T}: Draw a card, then you lose life equal to the number of cards in your hand."),
        )
}
