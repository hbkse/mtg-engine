use crate::helpers::{activated, creatures_you_control, mana};
use crate::ids::THE_JOLLY_BALLOON_MAN;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// The Jolly Balloon Man: Haste
// {1}, {T}: Create a token that's a copy of another target creature you control, except it's a 1/1 red Balloon creature in addition to its other colors and types and it has flying and haste. Sacrifice it at the beginning of the next end step. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_JOLLY_BALLOON_MAN,
        "The Jolly Balloon Man",
        "{1}{R}{W}",
        &["Human", "Clown"],
        1,
        4,
    )
    .legendary()
    .with_keywords(&[Haste])
    .with_ability(
        activated(
            vec![mana("{1}"), Cost::Tap],
            vec![TargetSpec::object(creatures_you_control().other())],
            Effect::seq(vec![
                // Rule 707.9b: the exceptions are part of the copiable values.
                Effect::CreateTokenCopies {
                    attached_to: None,
                    tapped: false,
                    of: Objects::Target(0),
                    count: 1.into(),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        power_toughness: Some((1, 1)),
                        add_colors: vec![Color::Red],
                        add_types: vec![CardType::Creature],
                        add_subtypes: vec!["Balloon".into()],
                        add_abilities: vec![Ability::Keyword(Flying), Ability::Keyword(Haste)],
                        ..Default::default()
                    },
}.named("created"),
                // Rule 603.7c: the delayed ability refers to every token
                // created (two with a token doubler), the objects it was
                // created about.
                Effect::delayed(DelayedAt::NextEndStep, Effect::sacrifice(Objects::named("created"))),
            ]),
            true,
            false,
            None,
        )
        .with_text("{1}, {T}: Create a token that's a copy of another target creature you control, except it's a 1/1 red Balloon creature in addition to its other colors and types and it has flying and haste. Sacrifice it at the beginning of the next end step. Activate only as a sorcery."),
    )
}
