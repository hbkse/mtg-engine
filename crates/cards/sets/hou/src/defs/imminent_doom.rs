use crate::helpers::*;
use crate::ids::IMMINENT_DOOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Imminent Doom: This enchantment enters with a doom counter on it.
// Whenever you cast a spell with mana value equal to the number of doom counters on this enchantment, this enchantment deals that much damage to any target. Then put a doom counter on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(IMMINENT_DOOM, "Imminent Doom", "{2}{R}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("doom"),
            count: Amount::Fixed(1),
            condition: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().mana_value_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("doom")),
                    }),
                ),
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        // Its mana value is the counters as the ability triggered.
                        amount: Amount::Quantity {
                            of: Objects::Triggering,
                            what: Quantity::ManaValue,
                        },
                    },
                    put_counters(Objects::This, named("doom"), 1),
                ]),
            )
            .with_text("Whenever you cast a spell with mana value equal to the number of doom counters on this enchantment, this enchantment deals that much damage to any target. Then put a doom counter on this enchantment."),
        )
}
