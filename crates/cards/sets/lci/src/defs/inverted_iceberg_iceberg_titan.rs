use crate::helpers::*;
use crate::ids::INVERTED_ICEBERG_ICEBERG_TITAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Inverted Iceberg: When this artifact enters, mill a card, then draw a card. (To mill a card, put the top card of your library into your graveyard.)
// Craft with artifact {4}{U}{U} ({4}{U}{U}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Iceberg Titan: Whenever this creature attacks, you may tap or untap target artifact or creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(INVERTED_ICEBERG_ICEBERG_TITAN, "Inverted Iceberg", "{1}{U}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(1),
                },
                Effect::draw(1),
            ]))
            .with_text("When this artifact enters, mill a card, then draw a card."),
        )
        .with_ability(craft_with("artifact", CardType::Artifact, "{4}{U}{U}"))
        .with_back_face(
            CardDefinition::creature(
                INVERTED_ICEBERG_ICEBERG_TITAN,
                "Iceberg Titan",
                "",
                &["Golem"],
                6,
                6,
            )
            .also_type(CardType::Artifact)
            .with_color_indicator(&[Color::Blue])
            .with_ability(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![TargetSpec::object(artifact_or_creature())],
                    Effect::Optional {
                        effect: Box::new(Effect::ChoiceOf(vec![
                            Effect::Tap(Objects::Target(0)),
                            Effect::Untap(Objects::Target(0)),
                        ])),
                    },
                )
                .with_text("Whenever this creature attacks, you may tap or untap target artifact or creature."),
            ),
        )
}
