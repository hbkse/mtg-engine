use crate::ids::GRAPPLING_HOOK;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Grappling Hook: Equipped creature has double strike.
// Whenever equipped creature attacks, you may have target creature block it this turn if able.
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(GRAPPLING_HOOK, "Grappling Hook", "{4}", "{4}")
        .with_ability(Ability::grant(
            ObjectFilter::attached(),
            Keyword::DoubleStrike,
        ))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::must_block(Objects::Target(0), Objects::Triggering)),
                },
            )
            .with_text("Whenever equipped creature attacks, you may have target creature block it this turn if able."),
        )
}
