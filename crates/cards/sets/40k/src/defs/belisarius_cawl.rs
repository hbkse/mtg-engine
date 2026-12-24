use crate::helpers::*;
use crate::ids::BELISARIUS_CAWL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Belisarius Cawl: Ultima Founding — {T}, Tap two untapped artifacts you control: Create a 2/2 white Astartes Warrior creature token with vigilance.
// Master of Machines — {T}, Tap X untapped creatures you control: Look at the top X cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BELISARIUS_CAWL, "Belisarius Cawl", "{2}{W}{U}", &["Human"], 2, 4)
        .legendary()
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::tap_matching(ObjectFilter::permanent().with_type(CardType::Artifact).you_control(), 2)],
                vec![],
                Effect::create_tokens(token("40k", token_ids::ASTARTES_WARRIOR_2_2_WHITE), 1),
            )
            .with_text("Ultima Founding — {T}, Tap two untapped artifacts you control: Create a 2/2 white Astartes Warrior creature token with vigilance."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::TapXMatching(creatures_you_control().tapped(false))],
                vec![],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::TopOfLibraryAmount(Amount::X),
                    filter: ObjectFilter::card_in_library().with_type(CardType::Artifact),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::BottomOfLibraryRandomOrder,
                    together: vec![],
                },
            )
            .with_text("Master of Machines — {T}, Tap X untapped creatures you control: Look at the top X cards of your library. You may reveal an artifact card from among them and put it into your hand. Put the rest on the bottom of your library in a random order."),
        )
}
