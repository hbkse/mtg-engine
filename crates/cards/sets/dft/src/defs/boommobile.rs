use crate::helpers::*;
use crate::ids::BOOMMOBILE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaRestriction;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Boommobile: When this Vehicle enters, add four mana of any one color. Spend this mana only to activate abilities.
// Exhaust — {X}{2}{R}: This Vehicle deals X damage to any target. Put a +1/+1 counter on this Vehicle. (Activate each exhaust ability only once.)
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BOOMMOBILE, "Boommobile", "{2}{R}{R}")
        .with_subtypes(&["Vehicle"])
        .with_pt(5, 5)
        .with_ability(
            // A triggered ability, not a mana ability (605.1a), so it uses
            // the stack.
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::ProduceMana {
                    mana: ManaProduce::Choice {
                        options: all_colors(),
                        count: 4,
                    },
                    restriction: Some(ManaRestriction {
                        equip_abilities: false,
                        spells: None,
                        abilities_of: Some(ObjectFilter::in_zone(FilterZone::Any)),
                        other_costs: false,
                        ..Default::default()
                    }),
                    rider: None,
                    persistent: false,
                },
            )
            .with_text("When this Vehicle enters, add four mana of any one color. Spend this mana only to activate abilities."),
        )
        .with_ability(
            Ability::exhaust(
                vec![mana("{X}{2}{R}")],
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::X,
                    },
                    Effect::plus_one_counters_on_self(1),
                ]),
                false,
            )
            .with_text("Exhaust — {X}{2}{R}: This Vehicle deals X damage to any target. Put a +1/+1 counter on this Vehicle."),
        )
        .with_ability(Ability::crew(2))
}
