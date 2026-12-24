use crate::helpers::*;
use crate::ids::SOLAR_BLAST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Solar Blast: Solar Blast deals 3 damage to any target.
// Cycling {1}{R}{R} ({1}{R}{R}, Discard this card: Draw a card.)
// When you cycle this card, you may have it deal 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SOLAR_BLAST, "Solar Blast", "{3}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
        .with_ability(Ability::cycling("{1}{R}{R}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::any_target()],
                may(Effect::damage(1, 0)),
            )
            .with_text("When you cycle this card, you may have it deal 1 damage to any target."),
        )
}
