use crate::helpers::*;
use crate::ids::RAVENOUS_GIGANTOTHERIUM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Ravenous Gigantotherium: Devour 3 (As this creature enters, you may sacrifice any number of creatures. It enters with three times that many +1/+1 counters on it.)
// When this creature enters, it deals X damage divided as you choose among up to X target creatures, where X is its power. Each of those creatures deals damage equal to its power to this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAVENOUS_GIGANTOTHERIUM,
        "Ravenous Gigantotherium",
        "{5}{G}{G}",
        &["Beast"],
        3,
        3,
    )
    .with_ability(Ability::devour(3))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            // Rules 601.2d / 603.3d: X is its power as the damage is divided,
            // as this goes on the stack; each target gets at least 1, so
            // there are at most X.
            vec![TargetSpec::creature().divided_amount(Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            })],
            Effect::seq(vec![
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
                // Before those dealt lethal damage die (ruling), all of them
                // at once.
                Effect::DealDamage {
                    from: Objects::EachTarget,
                    to: DamageTo::Each(ObjectFilter::attached_self()),
                    amount: Amount::Quantity {
                        of: Objects::DamageSource,
                        what: Quantity::Power,
                    },
                },
            ]),
        )
        .with_text("When this creature enters, it deals X damage divided as you choose among up to X target creatures, where X is its power. Each of those creatures deals damage equal to its power to this creature."),
    )
}
