use crate::helpers::*;
use crate::ids::STALKING_YETI;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stalking Yeti: When this creature enters, if it's on the battlefield, it deals damage equal to its power to target creature an opponent controls and that creature deals damage equal to its power to this creature.
// {2}{S}: Return this creature to its owner's hand. Activate only as a sorcery. ({S} can be paid with one mana from a snow source.)
pub fn card() -> CardDefinition {
    let power_of = |what: Objects| Amount::Quantity {
        of: what,
        what: Quantity::Power,
    };
    CardDefinition::creature(STALKING_YETI, "Stalking Yeti", "{2}{R}{R}", &["Yeti"], 3, 3)
        .with_supertype(Supertype::Snow)
        .with_ability(
            // Rules 603.4 / 120.3 / 120.4a: both damages in one
            // instruction, at the same time; not a fight (701.14).
            Ability::triggered_if(
                Trigger::this_enters(),
                // Rule 603.4: "if it's on the battlefield", now (the
                // source itself, not as it last existed).
                Condition::Matches {
                    what: Objects::Matching(ObjectFilter::attached_self()),
                    filter: ObjectFilter::permanent(),
                },
                vec![TargetSpec::object(
                    ObjectFilter::creature().opponent_controls(),
                )],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: power_of(Objects::This),
                }
                .and_deals(
                    Objects::Target(0),
                    DamageTo::Each(ObjectFilter::attached_self()),
                    power_of(Objects::Target(0)),
                ),
            )
            .with_text("When this creature enters, if it's on the battlefield, it deals damage equal to its power to target creature an opponent controls and that creature deals damage equal to its power to this creature."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{2}{S}")],
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("{2}{S}: Return this creature to its owner's hand. Activate only as a sorcery."),
        )
}
