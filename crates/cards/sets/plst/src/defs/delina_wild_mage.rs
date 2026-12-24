use crate::ids::DELINA_WILD_MAGE;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Delina, Wild Mage: Whenever Delina attacks, choose target creature you control, then roll a d20.
// 1—14 | Create a tapped and attacking token that's a copy of that creature, except it's not legendary and it has "At end of combat, exile this token."
// 15—20 | Create one of those tokens. You may roll again.
pub fn card() -> CardDefinition {
    // Rules 707.9b / 508.4: the copy is tapped and attacking.
    let token_copy = || {
        Effect::seq(vec![
            Effect::CreateTokenCopies {
                attached_to: None,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions {
                    not_legendary: true,
                    add_abilities: vec![
                        Ability::triggered(
                            Trigger::step_begins(Step::EndOfCombat, Who::Any),
                            vec![],
                            Effect::exile(Objects::This),
                        )
                        .with_text("At end of combat, exile this token."),
                    ],
                    ..Default::default()
                },
                tapped: true,
            }
            .named("created"),
            Effect::PutIntoCombatAttacking(Objects::named("created")),
        ])
    };
    CardDefinition::creature(
        DELINA_WILD_MAGE,
        "Delina, Wild Mage",
        "{3}{R}",
        &["Elf", "Shaman"],
        3,
        2,
    )
    .legendary()
    // Rules 706.3a / 706.3c.
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::creature().you_control())],
            Effect::roll_die(
                20,
                vec![
                    (1, 14, token_copy()),
                    (
                        15,
                        20,
                        Effect::seq(vec![
                            token_copy(),
                            Effect::Optional {
                                effect: Box::new(Effect::RollAgain),
                            },
                        ]),
                    ),
                ],
            ),
        )
        .with_text("Whenever Delina attacks, choose target creature you control, then roll a d20."),
    )
}
