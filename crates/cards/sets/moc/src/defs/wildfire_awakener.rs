use crate::helpers::*;
use crate::ids::WILDFIRE_AWAKENER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Wildfire Awakener: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// When this creature enters, create X 1/1 red Elemental creature tokens with "Whenever this token becomes tapped, it deals 1 damage to target player."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WILDFIRE_AWAKENER,
        "Wildfire Awakener",
        "{X}{1}{R}{W}",
        &["Human", "Wizard"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Convoke])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token(
                    "moc",
                    token_ids::ELEMENTAL_1_1_RED_WHENEVER_THIS_CREATURE_BECOMES,
                ),
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::ValueOfX,
                },
            ),
        )
        .with_text("When this creature enters, create X 1/1 red Elemental creature tokens with \"Whenever this token becomes tapped, it deals 1 damage to target player.\""),
    )
}
