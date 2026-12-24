use crate::ids::VISAGE_OF_DREAD_DREAD_OSSEOSAUR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Visage of Dread: When this artifact enters, target opponent reveals their hand. You choose an artifact or creature card from it. That player discards that card.
// Craft with two creatures {5}{B} ({5}{B}, Exile this artifact, Exile the two from among creatures you control and/or creature cards in your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Dread Osseosaur: Menace
// Whenever this creature enters or attacks, you may mill two cards. (You may put the top two cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VISAGE_OF_DREAD_DREAD_OSSEOSAUR, "Visage of Dread", "{1}{B}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::opponent()],
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
                    filter: ObjectFilter::card_in_hand()
                        .any_type(&[CardType::Artifact, CardType::Creature]),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Graveyard,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            )
            .with_text("When this artifact enters, target opponent reveals their hand. You choose an artifact or creature card from it. That player discards that card."),
        )
        .with_ability(Ability::craft(
            "two creatures",
            ObjectFilter::in_zone(FilterZone::Any).with_type(CardType::Creature),
            craft::exactly(2),
            "{5}{B}",
        ))
        .with_back_face(
            CardDefinition::creature(
                VISAGE_OF_DREAD_DREAD_OSSEOSAUR,
                "Dread Osseosaur",
                "",
                &["Dinosaur", "Skeleton", "Horror"],
                5,
                4,
            )
            .with_color_indicator(&[Color::Black])
            .with_keywords(&[Keyword::Menace])
            .with_ability(
                Ability::triggered(
                    Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                    vec![],
                    Effect::Optional {
                        effect: Box::new(Effect::Mill {
                            player: PlayerRef::Controller,
                            count: Amount::Fixed(2),
                        }),
                    },
                )
                .with_text("Whenever this creature enters or attacks, you may mill two cards."),
            ),
        )
}
