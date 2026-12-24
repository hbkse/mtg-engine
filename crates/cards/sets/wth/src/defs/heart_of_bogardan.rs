use crate::ids::HEART_OF_BOGARDAN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::*;

// Heart of Bogardan: Cumulative upkeep {2} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When a player doesn't pay this enchantment's cumulative upkeep, this enchantment deals X damage to target player or planeswalker and each creature that player or that planeswalker's controller controls, where X is twice the number of age counters on this enchantment minus 2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HEART_OF_BOGARDAN, "Heart of Bogardan", "{2}{R}{R}")
        .with_ability(Ability::cumulative_upkeep("{2}"))
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::CumulativeUpkeepUnpaid)
                        .object(ObjectFilter::attached_self()),
                ),
                vec![TargetSpec::player_or_planeswalker()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Several(vec![
                        DamageTo::Target(0),
                        DamageTo::Each(
                            ObjectFilter::creature().controlled_by_target_or_its_controller(0),
                        ),
                    ]),
                    // Rule 608.2h: the counters it had as it was sacrificed.
                    amount: Amount::Plus(
                        Box::new(Amount::Scaled(Box::new(Amount::age_counters()), 2)),
                        -2,
                    ),
                },
            )
            .with_text("When a player doesn't pay this enchantment's cumulative upkeep, this enchantment deals X damage to target player or planeswalker and each creature that player or that planeswalker's controller controls, where X is twice the number of age counters on this enchantment minus 2."),
        )
}
