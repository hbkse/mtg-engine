use crate::ids::MAGMATIC_CORE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Magmatic Core: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of your end step, this enchantment deals X damage divided as you choose among any number of target creatures, where X is the number of age counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MAGMATIC_CORE, "Magmatic Core", "{2}{R}{R}")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                // Rules 601.2d / 603.3d: X is computed, and divided, as the
                // ability is put on the stack.
                vec![TargetSpec::object(ObjectFilter::creature())
                    .divided_amount(Amount::age_counters())],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::EachTarget,
                    amount: Amount::Listings,
                },
            )
            .with_text("At the beginning of your end step, this enchantment deals X damage divided as you choose among any number of target creatures, where X is the number of age counters on it."),
        )
}
