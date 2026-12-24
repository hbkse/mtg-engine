use crate::ids::OLD_FAT_SPIDER;
use mtg_engine_core::ability::{Ability, Keyword::*, Restriction, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Old Fat Spider: Reach
// This creature can't be blocked by creatures with power 2 or less.
// Whenever this creature becomes the target of a spell or ability an opponent controls, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLD_FAT_SPIDER,
        "Old Fat Spider",
        "{4}{G}{G}",
        &["Spider"],
        6,
        7,
    )
    .with_keywords(&[Reach])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever this creature becomes the target of a spell or ability an opponent controls, draw a card."),
    )
}
