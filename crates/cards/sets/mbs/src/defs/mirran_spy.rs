use crate::ids::MIRRAN_SPY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mirran Spy: Flying
// Whenever you cast an artifact spell, you may untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRRAN_SPY, "Mirran Spy", "{2}{U}", &["Drone"], 1, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell().with_type(CardType::Artifact)),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::Untap(Objects::Target(0))),
                },
            )
            .with_text("Whenever you cast an artifact spell, you may untap target creature."),
        )
}
