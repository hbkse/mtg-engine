use crate::helpers::*;
use crate::ids::SILVER_WYVERN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Silver Wyvern: Flying
// {U}: Change the target of target spell or ability that targets only this creature. The new target must be a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVER_WYVERN,
        "Silver Wyvern",
        "{3}{U}{U}",
        &["Drake"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![TargetSpec::spell_or_ability_that_targets_only(
                ObjectFilter::attached_self(),
            )],
            Effect::change_target_to(0, TargetFilter::Object(ObjectFilter::creature())),
        )
        .with_text("{U}: Change the target of target spell or ability that targets only this creature. The new target must be a creature."),
    )
}
