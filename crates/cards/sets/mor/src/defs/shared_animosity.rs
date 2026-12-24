use crate::helpers::*;
use crate::ids::SHARED_ANIMOSITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Shared Animosity: Whenever a creature you control attacks, it gets +1/+0 until end of turn for each other attacking creature that shares a creature type with it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHARED_ANIMOSITY, "Shared Animosity", "{2}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(creatures_you_control()),
                vec![],
                Effect::Pump {
                    what: Objects::Triggering,
                    power: count(
                        creatures_you_control()
                            .attacking()
                            .except(ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)))
                            .shares(
                                mtg_engine_core::target::SharedQuality::CreatureType,
                                ObjectFilter::permanent().with(Predicate::Is(Objects::Triggering)),
                            ),
                    ),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("Whenever a creature you control attacks, it gets +1/+0 until end of turn for each other attacking creature that shares a creature type with it."),
        )
}
