use crate::helpers::*;
use crate::ids::MANA_BLOOM;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Mana Bloom: This enchantment enters with X charge counters on it.
// Remove a charge counter from this enchantment: Add one mana of any color. Activate only once each turn.
// At the beginning of your upkeep, if this enchantment has no charge counters on it, return it to its owner's hand.
pub fn card() -> CardDefinition {
    let mut bloom = mana_ability(
        vec![Cost::RemoveCounters {
            counter: named("charge"),
            count: 1,
        }],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    );
    // Rule 602.5b.
    if let Ability::Activated(a) = &mut bloom {
        a.once_per_turn = true;
    }
    CardDefinition::enchantment(MANA_BLOOM, "Mana Bloom", "{X}{G}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: named("charge"),
            count: Amount::X,
            condition: None,
        }))
        .with_ability(bloom)
        .with_ability(
            Ability::triggered_if(
                Trigger::your_upkeep(),
                Condition::AmountEquals {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("charge")),
                    },
                    n: 0,
                },
                vec![],
                Effect::ReturnToHand(Objects::This),
            )
            .with_text("At the beginning of your upkeep, if this enchantment has no charge counters on it, return it to its owner's hand."),
        )
}
