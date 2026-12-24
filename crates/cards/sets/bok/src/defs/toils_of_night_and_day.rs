use crate::ids::TOILS_OF_NIGHT_AND_DAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Toils of Night and Day: You may tap or untap target permanent, then you may tap or untap another target permanent.
pub fn card() -> CardDefinition {
    let twiddle = |i: usize| Effect::Optional {
        effect: Box::new(Effect::ChoiceOf(vec![
            Effect::Tap(Objects::Target(i)),
            Effect::Untap(Objects::Target(i)),
        ])),
    };
    CardDefinition::instant(TOILS_OF_NIGHT_AND_DAY, "Toils of Night and Day", "{2}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![
                TargetSpec::permanent(),
                TargetSpec::permanent().different_from_target(0),
            ],
            Effect::seq(vec![twiddle(0), twiddle(1)]),
        )
}
