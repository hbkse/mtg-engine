use crate::helpers::*;
use crate::ids::SUNFIRE_BALM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sunfire Balm: Prevent the next 4 damage that would be dealt to any target this turn.
// Cycling {1}{W} ({1}{W}, Discard this card: Draw a card.)
// When you cycle this card, you may prevent the next 1 damage that would be dealt to any target this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SUNFIRE_BALM, "Sunfire Balm", "{2}{W}")
        .spell(
            vec![TargetSpec::any_target()],
            Effect::prevent_next_damage_to_target(0, Amount::Fixed(4)),
        )
        .with_ability(Ability::cycling("{1}{W}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::any_target()],
                may(Effect::prevent_next_damage_to_target(0, Amount::Fixed(1))),
            )
            .with_text("When you cycle this card, you may prevent the next 1 damage that would be dealt to any target this turn."),
        )
}
