use crate::ids::GNOLL_HUNTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Gnoll Hunter: Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GNOLL_HUNTER, "Gnoll Hunter", "{1}{G}", &["Gnoll"], 2, 2).with_ability(
        // Rules 207.2c / 603.4.
        Ability::triggered_if(
            Trigger::this_attacks(),
            Condition::attacked_with_total_power(6),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6 or greater this combat, put a +1/+1 counter on this creature."),
    )
}
