use crate::helpers::*;
use crate::ids::ORTHION_HERO_OF_LAVABRINK;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword::Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Orthion, Hero of Lavabrink: {1}{R}, {T}: Create a token that's a copy of another target creature you control. It gains haste. Sacrifice it at the beginning of the next end step. Activate only as a sorcery.
// {6}{R}{R}{R}, {T}: Create five tokens that are copies of another target creature you control. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let copies = |count: i32| {
        Effect::seq(vec![
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(count),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions::default(),
            }
            .named("created"),
            gains_keyword_indefinitely(Objects::named("created"), Haste),
            at_next_end_step(Effect::sacrifice(Objects::named("created"))),
        ])
    };
    CardDefinition::creature(
        ORTHION_HERO_OF_LAVABRINK,
        "Orthion, Hero of Lavabrink",
        "{3}{R}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{1}{R}"), Cost::Tap],
            vec![TargetSpec::creature().you_control().other()],
            copies(1),
        )
        .with_text("{1}{R}, {T}: Create a token that's a copy of another target creature you control. It gains haste. Sacrifice it at the beginning of the next end step. Activate only as a sorcery."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{6}{R}{R}{R}"), Cost::Tap],
            vec![TargetSpec::creature().you_control().other()],
            copies(5),
        )
        .with_text("{6}{R}{R}{R}, {T}: Create five tokens that are copies of another target creature you control. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery."),
    )
}
