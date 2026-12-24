use crate::ids::GRANITE_WITNESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Granite Witness: Flying, vigilance
// Disguise {W/U}{W/U} (You may cast this card face down for {3} as a 2/2 creature with ward {2}. Turn it face up any time for its disguise cost.)
// When this creature is turned face up, you may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRANITE_WITNESS,
        "Granite Witness",
        "{2}{W}{U}",
        &["Gargoyle", "Detective"],
        3,
        2,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::disguise("{W/U}{W/U}"))
    .with_ability(
        Ability::triggered(
            Trigger::turned_face_up(),
            vec![TargetSpec::creature()],
            // "You may" with a required target: the target is chosen
            // regardless, then the effect is optional (rule 608.2d).
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("When this creature is turned face up, you may tap or untap target creature."),
    )
}
