use crate::helpers::*;
use crate::ids::RAKISH_HEIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Rakish Heir: Whenever a Vampire you control deals combat damage to a player, put a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAKISH_HEIR, "Rakish Heir", "{2}{R}", &["Vampire"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().you_control().subtype("Vampire"),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            plus_one(Objects::Triggering, 1),
        )
        .with_text("Whenever a Vampire you control deals combat damage to a player, put a +1/+1 counter on it."),
    )
}
