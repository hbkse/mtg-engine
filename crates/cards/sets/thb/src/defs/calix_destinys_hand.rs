use crate::ids::CALIX_DESTINYS_HAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Calix, Destiny's Hand: +1: Look at the top four cards of your library. You may reveal an enchantment card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order.
// −3: Exile target creature or enchantment you don't control until target enchantment you control leaves the battlefield.
// −7: Return all enchantment cards from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CALIX_DESTINYS_HAND,
        "Calix, Destiny's Hand",
        "{2}{G}{W}",
        "Calix",
        4,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(4),
                filter: ObjectFilter::card_in_library().with_type(CardType::Enchantment),
                min: 0,
                max: 1,
                destination: CardDestination::Hand,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        )
        .with_text("+1: Look at the top four cards of your library. You may reveal an enchantment card from among them and put that card into your hand. Put the rest on the bottom of your library in a random order."),
    )
    .with_ability(
        Ability::loyalty(
            -3,
            vec![
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .any_type(&[CardType::Creature, CardType::Enchantment])
                        .opponent_controls(),
                ),
                TargetSpec::object(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ),
            ],
            // Rule 610.3: until the second target leaves.
            Effect::ExileUntilLeaves {
                what: Objects::Target(0),
                until: Objects::Target(1),
            },
        )
        .with_text("−3: Exile target creature or enchantment you don't control until target enchantment you control leaves the battlefield."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::Matching(
                    ObjectFilter::card_in_graveyard()
                        .you_own()
                        .with_type(CardType::Enchantment),
                ),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("−7: Return all enchantment cards from your graveyard to the battlefield."),
    )
}
