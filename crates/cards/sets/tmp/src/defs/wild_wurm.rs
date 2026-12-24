use crate::ids::WILD_WURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Wild Wurm: When this creature enters, flip a coin. If you lose the flip, return this creature to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WILD_WURM, "Wild Wurm", "{3}{R}", &["Wurm"], 5, 4).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::flip_coin(None, Some(Effect::ReturnToHand(Objects::This))),
        )
        .with_text("When this creature enters, flip a coin. If you lose the flip, return this creature to its owner's hand."),
    )
}
