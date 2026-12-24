use crate::helpers::*;
use crate::ids::VOODOO_DOLL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voodoo Doll: At the beginning of your upkeep, put a pin counter on this artifact.
// At the beginning of your end step, if this artifact is untapped, destroy this artifact and it deals damage to you equal to the number of pin counters on it.
// {X}{X}, {T}: This artifact deals damage equal to the number of pin counters on it to any target. X is the number of pin counters on this artifact.
pub fn card() -> CardDefinition {
    let pins = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("pin")),
    };
    CardDefinition::artifact(VOODOO_DOLL, "Voodoo Doll", "{6}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, named("pin"), 1),
            )
            .with_text("At the beginning of your upkeep, put a pin counter on this artifact."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::permanent().tapped(false),
                },
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::This),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Players(PlayerRef::Controller),
                        amount: pins(),
                    },
                ]),
            )
            .with_text("At the beginning of your end step, if this artifact is untapped, destroy this artifact and it deals damage to you equal to the number of pin counters on it."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{X}{X}"), Cost::Tap],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: pins(),
                },
            )
            .with_x_is(pins())
            .with_text("{X}{X}, {T}: This artifact deals damage equal to the number of pin counters on it to any target. X is the number of pin counters on this artifact."),
        )
}
