use crate::helpers::*;
use crate::ids::ELADAMRI_KORVECDAL;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Eladamri, Korvecdal: You may look at the top card of your library any time.
// You may cast creature spells from the top of your library.
// {G}, {T}, Tap two untapped creatures you control: Reveal a card from your hand or the top card of your library. If you reveal a creature card this way, put it onto the battlefield. Activate only during your turn.
pub fn card() -> CardDefinition {
    let from_hand = || ObjectFilter::card_in_hand().you_control();
    let from_library = || ObjectFilter::card_in_library().you_control();
    let reveal_from_hand = || {
        Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, from_hand(), 1).named("chosen"),
            Effect::Reveal(Objects::named("chosen")).named("revealed"),
        ])
    };
    let reveal_top = || Effect::reveal_top(Amount::Fixed(1)).named("revealed");
    CardDefinition::creature(
        ELADAMRI_KORVECDAL,
        "Eladamri, Korvecdal",
        "{1}{G}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: from_library()
            .with_type(CardType::Creature)
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::Activated(ActivatedAbility {
        condition: Some(Condition::YourTurn),
        text: Some("{G}, {T}, Tap two untapped creatures you control: Reveal a card from your hand or the top card of your library. If you reveal a creature card this way, put it onto the battlefield. Activate only during your turn.".into()),
        ..ActivatedAbility::new(
            vec![
                mana("{G}"),
                Cost::Tap,
                Cost::tap_matching(creatures_you_control(), 2),
            ],
            vec![],
            Effect::seq(vec![
                // Rule 608.2d: an impossible option can't be chosen.
                Effect::if_else(
                    control_at_least(from_hand(), 1),
                    Effect::if_else(
                        control_at_least(from_library(), 1),
                        Effect::ChoiceOf(vec![reveal_from_hand().worded("A card from your hand"), reveal_top().worded("The top card of your library")]),
                        reveal_from_hand(),
                    ),
                    reveal_top(),
                ),
                Effect::when(
                    Condition::Matches {
                        what: Objects::named("revealed"),
                        filter: ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Creature),
                    },
                    Effect::put_onto_battlefield(Objects::named("revealed")),
                ),
            ]),
        )
    }))
}
