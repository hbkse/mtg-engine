use crate::helpers::*;
use crate::ids::SAURON_THE_NECROMANCER;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sauron, the Necromancer: Menace
// Whenever Sauron attacks, exile target creature card from your graveyard. Create a tapped and attacking token that's a copy of that card, except it's a 3/3 black Wraith with menace. At the beginning of the next end step, exile that token unless Sauron is your Ring-bearer.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAURON_THE_NECROMANCER,
        "Sauron, the Necromancer",
        "{3}{B}{B}",
        &["Avatar", "Horror"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                Effect::CreateTokenCopies {
                    of: Objects::named("exiled"),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    // By ruling, it's a Wraith instead of its other subtypes
                    // and black instead of its other colors.
                    except: CopyExceptions {
                        power_toughness: Some((3, 3)),
                        set_colors: Some(vec![Color::Black]),
                        set_subtypes: Some(vec!["Wraith".into()]),
                        add_abilities: vec![Ability::Keyword(Keyword::Menace)],
                        ..Default::default()
                    },
                    tapped: true,
                    attached_to: None,
                }
                .named("created"),
                // Rule 508.4: it enters attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::when(
                        // Once he has left the battlefield he's nobody's
                        // Ring-bearer.
                        Condition::Not(Box::new(Condition::AmountAtLeast {
                            amount: count(
                                ObjectFilter::attached_self()
                                    .you_control()
                                    .ring_bearer(true),
                            ),
                            n: 1,
                        })),
                        Effect::exile(Objects::named("created")),
                    ),
                ),
            ]),
        )
        .with_text("Whenever Sauron attacks, exile target creature card from your graveyard. Create a tapped and attacking token that's a copy of that card, except it's a 3/3 black Wraith with menace. At the beginning of the next end step, exile that token unless Sauron is your Ring-bearer."),
    )
}
