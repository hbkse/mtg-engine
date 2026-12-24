use crate::helpers::*;
use crate::ids::SPRING_LOADED_SAWBLADES_BLADEWHEEL_CHARIOT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spring-Loaded Sawblades: Flash
// When this artifact enters, it deals 5 damage to target tapped creature an opponent controls.
// Craft with artifact {3}{W} ({3}{W}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Bladewheel Chariot: Tap two other untapped artifacts you control: This Vehicle becomes an artifact creature until end of turn.
// Crew 1 (Tap any number of creatures you control with total power 1 or more: This Vehicle becomes an artifact creature until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        SPRING_LOADED_SAWBLADES_BLADEWHEEL_CHARIOT,
        "Spring-Loaded Sawblades",
        "{1}{W}",
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls().tapped(true),
            )],
            Effect::damage(5, 0),
        )
        .with_text("When this artifact enters, it deals 5 damage to target tapped creature an opponent controls."),
    )
    .with_ability(craft_with("artifact", CardType::Artifact, "{3}{W}"))
    .with_back_face(
        CardDefinition::artifact(
            SPRING_LOADED_SAWBLADES_BLADEWHEEL_CHARIOT,
            "Bladewheel Chariot",
            "",
        )
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_color_indicator(&[Color::White])
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(ObjectFilter::permanent()
                        .with_type(CardType::Artifact)
                        .you_control()
                        .other()
                        .tapped(false), 2)],
                vec![],
                becomes_artifact_creature(Objects::This, true),
            )
            .with_text("Tap two other untapped artifacts you control: This Vehicle becomes an artifact creature until end of turn."),
        )
        .with_ability(Ability::crew(1)),
    )
}
