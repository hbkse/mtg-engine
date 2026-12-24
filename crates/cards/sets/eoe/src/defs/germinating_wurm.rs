use crate::ids::GERMINATING_WURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Germinating Wurm: When this creature enters, you gain 2 life.
// Warp {1}{G} (You may cast this card from your hand for its warp cost. Exile this creature at the beginning of the next end step, then you may cast it from exile on a later turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GERMINATING_WURM,
        "Germinating Wurm",
        "{4}{G}",
        &["Plant", "Wurm"],
        5,
        5,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
    .with_ability(Ability::warp("{1}{G}"))
}
