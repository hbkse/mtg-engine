use crate::ids::BLIGHTCASTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType::Enchantment};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blightcaster: Whenever you cast an enchantment spell, you may have target creature get -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLIGHTCASTER,
        "Blightcaster",
        "{3}{B}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(Enchantment)),
            vec![TargetSpec::creature()],
            Effect::Optional {
                effect: Box::new(Effect::pump(0, -2, -2)),
            },
        )
        .with_text("Whenever you cast an enchantment spell, you may have target creature get -2/-2 until end of turn."),
    )
}
