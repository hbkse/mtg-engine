use crate::helpers::*;
use crate::ids::DOUBLE_JUMP_FLYING_KICK;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Double Jump // Flying Kick
// Double Jump ({1}{U}, Instant): Put a flying counter on target creature you control. Until end of turn, it has base power and toughness 5/5.
// Flying Kick ({1}{R}, Instant): Target creature you control deals damage equal to its power to target creature an opponent controls.
// Fuse (You may cast one or both halves of this card from your hand.)
pub fn card() -> CardDefinition {
    let id = DOUBLE_JUMP_FLYING_KICK;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Double Jump", "{1}{U}").spell(
            vec![TargetSpec::creature().you_control()],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("flying"), 1),
                Effect::set_base_power_toughness(
                    Objects::Target(0),
                    Amount::Fixed(5),
                    Amount::Fixed(5),
                    true,
                ),
            ]),
        ),
        CardDefinition::instant(id, "Flying Kick", "{1}{R}")
            .spell(
                vec![
                    TargetSpec::creature().you_control(),
                    TargetSpec::object(opponents_creature()),
                ],
                deals_its(0, 1, Quantity::Power),
            )
            .with_keywords(&[Keyword::Fuse]),
    )
}
