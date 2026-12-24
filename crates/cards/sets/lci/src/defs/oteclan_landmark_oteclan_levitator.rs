use crate::helpers::*;
use crate::ids::OTECLAN_LANDMARK_OTECLAN_LEVITATOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oteclan Landmark: When this artifact enters, scry 2.
// Craft with artifact {2}{W} ({2}{W}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Oteclan Levitator: Flying
// Whenever this creature attacks, target attacking creature without flying gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OTECLAN_LANDMARK_OTECLAN_LEVITATOR, "Oteclan Landmark", "{W}")
        .with_ability(
            Ability::when_enters(Effect::scry(2))
                .with_text("When this artifact enters, scry 2."),
        )
        .with_ability(craft_with("artifact", CardType::Artifact, "{2}{W}"))
        .with_back_face(
            CardDefinition::creature(
                OTECLAN_LANDMARK_OTECLAN_LEVITATOR,
                "Oteclan Levitator",
                "",
                &["Golem"],
                1,
                4,
            )
            .also_type(CardType::Artifact)
            .with_color_indicator(&[Color::White])
            .with_keywords(&[Keyword::Flying])
            .with_ability(
                Ability::triggered(
                    Trigger::this_attacks(),
                    vec![TargetSpec::object(
                        ObjectFilter::creature()
                            .attacking()
                            .without_keyword(Keyword::Flying),
                    )],
                    Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
                )
                .with_text("Whenever this creature attacks, target attacking creature without flying gains flying until end of turn."),
            ),
        )
}
