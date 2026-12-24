use crate::ids::JADELIGHT_RANGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Jadelight Ranger: When this creature enters, it explores, then it explores again. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard. Then repeat this process.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JADELIGHT_RANGER,
        "Jadelight Ranger",
        "{1}{G}{G}",
        &["Merfolk", "Scout", "Ranger"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::explore(), Effect::explore()]))
            .with_text("When this creature enters, it explores, then it explores again."),
    )
}
