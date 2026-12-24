use crate::ids::DOUBLE_MAJOR;
use mtg_engine_core::ability::CopyExceptions;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Double Major: Copy target creature spell you control, except it isn't legendary if the spell is legendary. (A copy of a creature spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(DOUBLE_MAJOR, "Double Major", "{G}{U}").spell(
        vec![TargetSpec::object(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_control(),
        )],
        Effect::copy_spell(0).copy_except(CopyExceptions {
            not_legendary: true,
            ..Default::default()
        }),
    )
}
