use crate::helpers::*;
use crate::ids::DIMINISHER_WITCH;
use crate::token_ids::CURSED;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Diminisher Witch: Bargain (You may sacrifice an artifact, enchantment, or token as you cast this spell.)
// When this creature enters, if it was bargained, create a Cursed Role token attached to target creature an opponent controls. (If you control another Role on it, put that one into the graveyard. Enchanted creature is 1/1.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DIMINISHER_WITCH,
        "Diminisher Witch",
        "{2}{U}",
        &["Human", "Warlock"],
        3,
        2,
    )
    .with_ability(Ability::bargain())
    .with_ability(
        // Rule 603.4: an intervening "if"; the target is chosen only when
        // it applies.
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::bargained(),
            vec![TargetSpec::object(ObjectFilter::creature().opponent_controls())],
            create_role(CURSED, Objects::Target(0)),
        )
        .with_text("When this creature enters, if it was bargained, create a Cursed Role token attached to target creature an opponent controls."),
    )
}
