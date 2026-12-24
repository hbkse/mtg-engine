use crate::ids::RESOUNDING_THUNDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Resounding Thunder: Resounding Thunder deals 3 damage to any target.
// Cycling {5}{B}{R}{G} ({5}{B}{R}{G}, Discard this card: Draw a card.)
// When you cycle this card, it deals 6 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(RESOUNDING_THUNDER, "Resounding Thunder", "{2}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
        .with_ability(Ability::cycling("{5}{B}{R}{G}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![TargetSpec::any_target()],
                Effect::damage(6, 0),
            )
            .with_text("When you cycle this card, it deals 6 damage to any target."),
        )
}
