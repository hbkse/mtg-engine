use crate::helpers::*;
use crate::ids::ASHIOK_NIGHTMARE_WEAVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, CharacteristicChanges, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Ashiok, Nightmare Weaver: +2: Exile the top three cards of target opponent's library.
// −X: Put a creature card with mana value X exiled with Ashiok onto the battlefield under your control. That creature is a Nightmare in addition to its other types.
// −10: Exile all cards from all opponents' hands and graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        ASHIOK_NIGHTMARE_WEAVER,
        "Ashiok, Nightmare Weaver",
        "{1}{U}{B}",
        "Ashiok",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            2,
            vec![TargetSpec::opponent()],
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Target(0),
                count: Box::new(Amount::Fixed(3)),
            }),
        )
        .with_text("+2: Exile the top three cards of target opponent's library."),
    )
    .with_ability(
        Ability::loyalty_minus_x(
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_exile()
                        .with_type(CardType::Creature)
                        .exiled_with_source()
                        .mana_value_amount(Amount::X),
                    1,
                ).named("chosen"),
                // Rule 611.2e: a Nightmare as it enters.
                Effect::EntersWith {
                    what: Objects::named("chosen"),
                    changes: CharacteristicChanges {
                        add_subtypes: strings(&["Nightmare"]),
                        ..Default::default()
                    },
                },
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
        .with_text("−X: Put a creature card with mana value X exiled with Ashiok onto the battlefield under your control. That creature is a Nightmare in addition to its other types."),
    )
    .with_ability(
        Ability::loyalty(
            -10,
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_hand().owned_by(ControllerFilter::Opponent),
                )),
                Effect::exile(Objects::Matching(
                    ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
                )),
            ]),
        )
        .with_text("−10: Exile all cards from all opponents' hands and graveyards."),
    )
}
