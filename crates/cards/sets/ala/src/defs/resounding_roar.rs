use crate::ids::RESOUNDING_ROAR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Resounding Roar: Target creature gets +3/+3 until end of turn.
// Cycling {5}{R}{G}{W} ({5}{R}{G}{W}, Discard this card: Draw a card.)
// When you cycle this card, target creature gets +6/+6 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESOUNDING_ROAR, "Resounding Roar", "{1}{G}")
        .spell(vec![TargetSpec::creature()], Effect::pump(0, 3, 3))
        .with_ability(Ability::cycling("{5}{R}{G}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::creature()],
                Effect::pump(0, 6, 6),
            )
            .with_text("When you cycle this card, target creature gets +6/+6 until end of turn."),
        )
}
