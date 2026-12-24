use crate::helpers::creatures_you_control;
use crate::ids::ANGELIC_BENEDICTION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Angelic Benediction: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// Whenever a creature you control attacks alone, you may tap target creature.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ANGELIC_BENEDICTION, "Angelic Benediction", "{3}{W}")
        .with_ability(Ability::exalted())
        .with_ability(
            Ability::triggered(
                Trigger::attacks_alone(creatures_you_control()),
                vec![TargetSpec::creature()],
                Effect::Optional {
                    effect: Box::new(Effect::Tap(Objects::Target(0))),
                },
            )
            .with_text(
                "Whenever a creature you control attacks alone, you may tap target creature.",
            ),
        )
}
