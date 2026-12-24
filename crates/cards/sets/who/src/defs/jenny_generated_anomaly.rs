use crate::ids::JENNY_GENERATED_ANOMALY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jenny, Generated Anomaly: Double strike
// Whenever Jenny deals combat damage to a player, it explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JENNY_GENERATED_ANOMALY,
        "Jenny, Generated Anomaly",
        "{2}{R}{W}",
        &["Time Lord", "Soldier"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::DoubleStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::explore(),
        )
        .with_text("Whenever Jenny deals combat damage to a player, it explores."),
    )
}
