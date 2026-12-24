use crate::helpers::*;
use crate::ids::{FEROZ_ULGROTHAS_WARDEN, FEROZS_BAN};
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;

// Feroz, Ulgrotha's Warden: +2: Create two 1/1 blue Bird creature tokens with flying.
// 0: Draw a card. You may put a permanent card with mana value 4 or less from your hand onto the battlefield.
// −7: Create a Feroz's Ban token. (It's a {6} artifact with "Creature spells cost {2} more to cast.")
// Feroz, Ulgrotha's Warden can be your commander.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(FEROZ_ULGROTHAS_WARDEN, "Feroz, Ulgrotha's Warden", "{3}{G}{W}{U}", "Feroz", 5)
        .legendary()
        .with_ability(
            Ability::loyalty(
                2,
                vec![],
                Effect::create_tokens(token("eve", token_ids::BIRD_1_1_BLUE_FLYING), 2),
            )
            .with_text("+2: Create two 1/1 blue Bird creature tokens with flying."),
        )
        .with_ability(
            Ability::loyalty(
                0,
                vec![],
                Effect::seq(vec![
                    Effect::draw(1),
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Controller),
                        filter: permanent_card(FilterZone::Hand).max_mana_value(4),
                        min: 0,
                        max: 1,
                        destination: CardDestination::Battlefield,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ]),
            )
            .with_text("0: Draw a card. You may put a permanent card with mana value 4 or less from your hand onto the battlefield."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![],
                Effect::CreateNamedToken {
                    player: PlayerRef::Controller,
                    card: FEROZS_BAN,
                    count: Amount::Fixed(1),
                },
            )
            .with_text("−7: Create a Feroz's Ban token."),
        )
}
