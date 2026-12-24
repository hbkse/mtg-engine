use crate::helpers::*;
use crate::ids::ASHIOK_NIGHTMARE_MUSE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ashiok, Nightmare Muse: +1: Create a 2/3 blue and black Nightmare creature token with "Whenever this token attacks or blocks, each opponent exiles the top two cards of their library."
// −3: Return target nonland permanent to its owner's hand, then that player exiles a card from their hand.
// −7: You may cast up to three spells from among face-up cards your opponents own from exile without paying their mana costs.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ASHIOK_NIGHTMARE_MUSE,
        "Ashiok, Nightmare Muse",
        "{3}{U}{B}",
        "Ashiok",
        5,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("thb", token_ids::NIGHTMARE_2_3_BLUE_BLACK), 1),
        )
        .with_text("+1: Create a 2/3 blue and black Nightmare creature token with \"Whenever this token attacks or blocks, each opponent exiles the top two cards of their library.\""),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![TargetSpec::object(nonland_permanent())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                Effect::ChooseCards {
                    chooser: PlayerRef::OwnerOfTarget(0),
                    from: CardSource::HandOf(PlayerRef::OwnerOfTarget(0)),
                    filter: ObjectFilter::card_in_hand(),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Exile,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        )
        .with_text("−3: Return target nonland permanent to its owner's hand, then that player exiles a card from their hand."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::cast_any_number(
                Objects::Matching(
                    ObjectFilter::card_in_exile()
                        .owned_by(ControllerFilter::Opponent)
                        .face_down(false),
                ),
                true,
            )
            .cast_up_to(3),
        )
        .with_text("−7: You may cast up to three spells from among face-up cards your opponents own from exile without paying their mana costs."),
    )
}
