use crate::ids::VORACIOUS_DRAGON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Voracious Dragon: Flying
// Devour 1 (As this creature enters, you may sacrifice any number of creatures. It enters with that many +1/+1 counters on it.)
// When this creature enters, it deals damage to any target equal to twice the number of Goblins it devoured.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VORACIOUS_DRAGON, "Voracious Dragon", "{3}{R}{R}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::devour(1))
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Scaled(
                        Box::new(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Devoured(ObjectFilter::permanent().subtype("Goblin")),
                        }),
                        2,
                    ),
                },
            )
            .with_text("When this creature enters, it deals damage to any target equal to twice the number of Goblins it devoured."),
        )
}
