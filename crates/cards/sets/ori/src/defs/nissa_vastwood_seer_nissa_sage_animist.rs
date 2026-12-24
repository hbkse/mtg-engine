use crate::helpers::*;
use crate::ids::NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CharacteristicChanges, Condition, Effect, Objects, PlayerRef,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nissa, Vastwood Seer: When Nissa enters, you may search your library for a basic Forest card, reveal it, put it into your hand, then shuffle.
// Whenever a land you control enters, if you control seven or more lands, exile Nissa, then return her to the battlefield transformed under her owner's control.
// // Nissa, Sage Animist: +1: Reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand.
// −2: Create Ashaya, the Awoken World, a legendary 4/4 green Elemental creature token.
// −7: Untap up to six target lands. They become 6/6 Elemental creatures. They're still lands.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    let top = || Objects::TopOfLibrary {
        of: PlayerRef::Controller,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::creature(
        NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST,
        "Nissa, Vastwood Seer",
        "{2}{G}",
        &["Elf", "Scout"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Optional {
            effect: Box::new(Effect::search_library(ObjectFilter::basic_land_card_in_library().subtype("Forest"), 1, CardDestination::Hand)),
        })
        .with_text("When Nissa enters, you may search your library for a basic Forest card, reveal it, put it into your hand, then shuffle."),
    )
    .with_ability(
        // Rule 603.4: an intervening "if"; 712.11a: she returns transformed.
        Ability::triggered_if(
            landfall(),
            control_at_least(land(), 7),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::Matching(ObjectFilter::attached_self())).named("exiled"),
                Effect::put_onto_battlefield_transformed(Objects::named("exiled"), PlayerRef::OwnerOfThis, None),
            ]),
        )
        .with_text("Whenever a land you control enters, if you control seven or more lands, exile Nissa, then return her to the battlefield transformed under her owner's control."),
    )
    .with_back_face(
        CardDefinition::planeswalker(
            NISSA_VASTWOOD_SEER_NISSA_SAGE_ANIMIST,
            "Nissa, Sage Animist",
            "",
            "Nissa",
            3,
        )
        .legendary()
        // Rule 204: its color indicator.
        .with_color_indicator(&[Color::Green])
        .with_ability(
            Ability::loyalty(
                1,
                vec![],
                Effect::seq(vec![
                    Effect::Reveal(top()),
                    Effect::if_else(
                        Condition::Matches {
                            what: top(),
                            filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        },
                        Effect::PutOntoBattlefield {
                            what: top(),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                        Effect::ReturnToHand(top()),
                    ),
                ]),
            )
            .with_text("+1: Reveal the top card of your library. If it's a land card, put it onto the battlefield. Otherwise, put it into your hand."),
        )
        .with_ability(
            Ability::loyalty(
                -2,
                vec![],
                Effect::create_tokens(token("ori", token_ids::ASHAYA_THE_AWOKEN_WORLD), 1),
            )
            .with_text("−2: Create Ashaya, the Awoken World, a legendary 4/4 green Elemental creature token."),
        )
        .with_ability(
            Ability::loyalty(
                -7,
                vec![TargetSpec::object(land()).up_to(Amount::Fixed(6))],
                Effect::seq(vec![
                    Effect::Untap(Objects::EachTarget),
                    // Rule 611.2a: it lasts indefinitely.
                    Effect::Continuous {
                        what: Objects::EachTarget,
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            add_types: vec![CardType::Creature],
                            add_subtypes: vec!["Elemental".into()],
                            set_base_pt: Some((6, 6)),
                            ..Default::default()
                        }),
                        until_end_of_turn: false,
                    },
                ]),
            )
            .with_text("−7: Untap up to six target lands. They become 6/6 Elemental creatures. They're still lands."),
        ),
    )
}
