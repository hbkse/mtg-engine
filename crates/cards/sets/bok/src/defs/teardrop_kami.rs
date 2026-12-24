use crate::ids::TEARDROP_KAMI;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Teardrop Kami: Sacrifice this creature: You may tap or untap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TEARDROP_KAMI, "Teardrop Kami", "{U}", &["Spirit"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::ChoiceOf(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Untap(Objects::Target(0)),
                ])),
            },
        )
        .with_text("Sacrifice this creature: You may tap or untap target creature."),
    )
}
