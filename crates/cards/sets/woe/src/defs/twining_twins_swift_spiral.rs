use crate::ids::TWINING_TWINS_SWIFT_SPIRAL;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Flying, Vigilance},
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Twining Twins: Flying, vigilance, ward {1}
// // Swift Spiral: Exile target nontoken creature. Return it to the battlefield under its owner's control at the beginning of the next end step. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TWINING_TWINS_SWIFT_SPIRAL,
        "Twining Twins",
        "{2}{U}{U}",
        &["Faerie", "Wizard"],
        4,
        4,
    )
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::ward("{1}", 0))
    .with_adventure(
        CardDefinition::instant(TWINING_TWINS_SWIFT_SPIRAL, "Swift Spiral", "{1}{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::object(ObjectFilter::creature().token(false))],
                Effect::seq(vec![
                    Effect::exile(Objects::Target(0)).named("exiled"),
                    Effect::delayed(
                        DelayedAt::NextEndStep,
                        Effect::PutOntoBattlefield {
                            what: Objects::named("exiled"),
                            owner_controls: true,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: None,
                        },
                    ),
                ]),
            ),
    )
}
