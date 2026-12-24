use crate::helpers::mana;
use mtg_engine_core::ability::Keyword::Flying;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

/// A colorless artifact token named Land Mine with "{R}, Sacrifice this
/// artifact: This artifact deals 2 damage to target attacking creature
/// without flying."
pub fn token() -> CardDefinition {
    CardDefinition::artifact_token("Land Mine", &[]).with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().attacking().without_keyword(Flying),
            )],
            Effect::damage(2, 0),
        )
        .with_text("{R}, Sacrifice this artifact: This artifact deals 2 damage to target attacking creature without flying."),
    )
}
