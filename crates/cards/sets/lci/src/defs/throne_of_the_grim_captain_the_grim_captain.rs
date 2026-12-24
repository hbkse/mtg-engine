use crate::helpers::*;
use crate::ids::THRONE_OF_THE_GRIM_CAPTAIN_THE_GRIM_CAPTAIN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter, Together};

// Throne of the Grim Captain: {T}: Mill two cards.
// Craft with a Dinosaur, a Merfolk, a Pirate, and a Vampire {4} ({4}, Exile this artifact, Exile the four from among permanents you control and/or cards in your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // The Grim Captain: Menace, trample, lifelink, hexproof
// Whenever The Grim Captain attacks, each opponent sacrifices a nonland permanent of their choice. Then you may put an exiled creature card used to craft The Grim Captain onto the battlefield under your control tapped and attacking.
pub fn card() -> CardDefinition {
    let types = ["Dinosaur", "Merfolk", "Pirate", "Vampire"];
    let each: Vec<ObjectFilter> = types
        .iter()
        .map(|t| ObjectFilter::in_zone(FilterZone::Any).subtype(t))
        .collect();
    // Rule 702.167b: each a permanent or a card of that subtype, each
    // material a different one of the four.
    let mut together = craft::exactly(4);
    together.push(Together::EachMatchesADifferent(each.clone()));
    CardDefinition::artifact(
        THRONE_OF_THE_GRIM_CAPTAIN_THE_GRIM_CAPTAIN,
        "Throne of the Grim Captain",
        "{2}",
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        )
        .with_text("{T}: Mill two cards."),
    )
    .with_ability(Ability::craft(
        "a Dinosaur, a Merfolk, a Pirate, and a Vampire",
        ObjectFilter::in_zone(FilterZone::Any).any_of(each),
        together,
        "{4}",
    ))
    .with_back_face(
        CardDefinition::creature(
            THRONE_OF_THE_GRIM_CAPTAIN_THE_GRIM_CAPTAIN,
            "The Grim Captain",
            "",
            &["Skeleton", "Spirit", "Pirate"],
            7,
            7,
        )
        .legendary()
        .with_color_indicator(&[Color::Black])
        .with_keywords(&[
            Keyword::Menace,
            Keyword::Trample,
            Keyword::Lifelink,
            Keyword::Hexproof,
        ])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::PlayerSacrifices {
                        player: PlayerRef::EachOpponent,
                        filter: nonland_permanent(),
                        count: Amount::Fixed(1),
                    },
                    // Rule 702.167c: one of the cards exiled to craft it.
                    Effect::ChooseObjects {
                        chooser: PlayerRef::Controller,
                        filter: ObjectFilter::used_to_craft_it().with_type(CardType::Creature),
                        count: Amount::Fixed(1),
                        add_to_chosen: false,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }.named("chosen"),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        tapped: true,
                        counters: vec![],
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                    }.named("entered"),
                    // Rule 508.4: attacking what its controller chooses.
                    Effect::PutIntoCombatAttacking(Objects::named("entered")),
                ]),
            )
            .with_text("Whenever The Grim Captain attacks, each opponent sacrifices a nonland permanent of their choice. Then you may put an exiled creature card used to craft The Grim Captain onto the battlefield under your control tapped and attacking."),
        ),
    )
}
