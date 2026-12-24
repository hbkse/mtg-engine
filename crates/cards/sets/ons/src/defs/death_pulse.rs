use crate::ids::DEATH_PULSE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Death Pulse: Target creature gets -4/-4 until end of turn.
// Cycling {1}{B}{B} ({1}{B}{B}, Discard this card: Draw a card.)
// When you cycle this card, you may have target creature get -1/-1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATH_PULSE, "Death Pulse", "{2}{B}{B}")
        .spell(
            vec![mtg_engine_core::target::TargetSpec::creature()],
            mtg_engine_core::effect::Effect::pump(0, -4, -4),
        )
        .with_ability(Ability::cycling("{1}{B}{B}"))
        .with_ability(
            Ability::triggered(
                mtg_engine_core::ability::Trigger::CycleThis,
                vec![mtg_engine_core::target::TargetSpec::creature()],
                mtg_engine_core::effect::Effect::Optional {
                    effect: Box::new(mtg_engine_core::effect::Effect::pump(0, -1, -1)),
                },
            )
            .with_text("When you cycle this card, you may have target creature get -1/-1 until end of turn."),
        )
}
