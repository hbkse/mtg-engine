use crate::helpers::*;
use crate::ids::LEGION_EXTRUDER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Legion Extruder: When this artifact enters, it deals 2 damage to any target.
// {2}, {T}, Sacrifice another artifact: Create a 3/3 colorless Golem artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LEGION_EXTRUDER, "Legion Extruder", "{1}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text("When this artifact enters, it deals 2 damage to any target."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .other(),
                    ),
                ],
                vec![],
                Effect::create_tokens(token("big", token_ids::GOLEM_3_3_COLORLESS_ARTIFACT), 1),
            )
            .with_text("{2}, {T}, Sacrifice another artifact: Create a 3/3 colorless Golem artifact creature token."),
        )
}
