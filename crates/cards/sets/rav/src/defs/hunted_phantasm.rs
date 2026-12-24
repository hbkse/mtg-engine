use crate::helpers::*;
use crate::ids::HUNTED_PHANTASM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hunted Phantasm: This creature can't be blocked.
// When this creature enters, target opponent creates five 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HUNTED_PHANTASM,
        "Hunted Phantasm",
        "{1}{U}{U}",
        &["Spirit"],
        4,
        6,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlocked,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::create_tokens_for(
                PlayerRef::Target(0),
                token("rav", token_ids::GOBLIN_1_1_RED),
                Amount::Fixed(5),
            ),
        )
        .with_text("When this creature enters, target opponent creates five 1/1 red Goblin creature tokens."),
    )
}
