use crate::helpers::*;
use crate::ids::FLAMEWRIGHT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Flamewright: {1}, {T}: Create a 1/1 colorless Construct artifact creature token with defender.
// {T}, Sacrifice a creature with defender: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMEWRIGHT,
        "Flamewright",
        "{R}{W}",
        &["Human", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::create_tokens(
                token("cns", token_ids::CONSTRUCT_1_1_COLORLESS_ARTIFACT_DEFENDER),
                1,
            ),
        )
        .with_text(
            "{1}, {T}: Create a 1/1 colorless Construct artifact creature token with defender.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(ObjectFilter::creature().with_keyword(Keyword::Defender)),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "{T}, Sacrifice a creature with defender: This creature deals 1 damage to any target.",
        ),
    )
}
