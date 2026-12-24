use crate::ids::PAINSMITH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Painsmith: Whenever you cast an artifact spell, you may have target creature get +2/+0 and gain deathtouch until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PAINSMITH, "Painsmith", "{1}{B}", &["Human", "Artificer"], 2, 1)
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::pump(0, 2, 0),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
                    ])),
                },
            )
            .with_text("Whenever you cast an artifact spell, you may have target creature get +2/+0 and gain deathtouch until end of turn."),
        )
}
