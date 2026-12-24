use crate::ids::PHANTOM_STEED;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Phantom Steed: Flash
// When this creature enters, exile another target creature you control until this creature leaves the battlefield.
// Whenever this creature attacks, create a tapped and attacking token that's a copy of the exiled card, except it's an Illusion in addition to its other types. Sacrifice that token at end of combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHANTOM_STEED,
        "Phantom Steed",
        "{3}{U}",
        &["Horse", "Illusion"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: true,
            },
        )
        .with_text("When this creature enters, exile another target creature you control until this creature leaves the battlefield."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                // Rule 607.2a: linked to the first ability; 707.9b.
                Effect::CreateTokenCopies {
                    of: Objects::ExiledWithThis,
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: CopyExceptions {
                        add_subtypes: vec!["Illusion".into()],
                        ..Default::default()
                    },
                    tapped: true,
                    attached_to: None,
                }
                .named("created"),
                // Rule 508.4.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                Effect::delayed(
                    DelayedAt::EndOfCombat,
                    Effect::sacrifice(Objects::named("created")),
                ),
            ]),
        )
        .with_text("Whenever this creature attacks, create a tapped and attacking token that's a copy of the exiled card, except it's an Illusion in addition to its other types. Sacrifice that token at end of combat."),
    )
}
