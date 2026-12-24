use crate::ids::IAN_THE_RECKLESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ian the Reckless: Whenever Ian the Reckless attacks, if it's modified, you may have it deal damage equal to its power to you and any target. (Equipment, Auras you control, and counters are modifications.)
pub fn card() -> CardDefinition {
    let power = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Power,
    };
    CardDefinition::creature(IAN_THE_RECKLESS, "Ian the Reckless", "{1}{R}", &["Human", "Warrior"], 2, 1)
        .legendary()
        .with_ability(
            Ability::triggered_if(
                Trigger::this_attacks(),
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::creature().modified(true),
                },
                vec![TargetSpec::any_target()],
                Effect::Optional {
                    effect: Box::new(Effect::damage_at_once(
                        Objects::This,
                        vec![
                            (DamageTo::Players(PlayerRef::Controller), power()),
                            (DamageTo::Target(0), power()),
                        ],
                    )),
                },
            )
            .with_text("Whenever Ian the Reckless attacks, if it's modified, you may have it deal damage equal to its power to you and any target. (Equipment, Auras you control, and counters are modifications.)"),
        )
}
