use crate::ids::GRIFFIN_CANYON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Griffin Canyon: {T}: Add {C}.
// {T}: Untap target Griffin. If it's a creature, it gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(GRIFFIN_CANYON, "Griffin Canyon")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::permanent().subtype("Griffin"),
                )],
                Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    Effect::when(
                        Condition::Matches {
                            what: Objects::Target(0),
                            filter: ObjectFilter::creature(),
                        },
                        Effect::pump(0, 1, 1),
                    ),
                ]),
            )
            .with_text(
                "{T}: Untap target Griffin. If it's a creature, it gets +1/+1 until end of turn.",
            ),
        )
}
