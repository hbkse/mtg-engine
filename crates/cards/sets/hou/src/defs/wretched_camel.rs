use crate::helpers::*;
use crate::ids::WRETCHED_CAMEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wretched Camel: When this creature dies, if you control a Desert or there is a Desert card in your graveyard, target player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WRETCHED_CAMEL, "Wretched Camel", "{1}{B}", &["Zombie", "Camel"], 2, 1)
    .with_ability(
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::attached_self()),
            Condition::Any(vec![
        control_at_least(ObjectFilter::permanent().subtype("Desert"), 1),
        Condition::AmountAtLeast {
            amount: count(ObjectFilter::card_in_graveyard().you_own().subtype("Desert")),
            n: 1,
        },
    ]),
            vec![TargetSpec::player()],
            discard_for(1, PlayerRef::Target(0)),
        )
        .with_text("When this creature dies, if you control a Desert or there is a Desert card in your graveyard, target player discards a card."),
    )
}
