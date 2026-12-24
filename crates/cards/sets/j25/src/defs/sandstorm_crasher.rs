use crate::helpers::*;
use crate::ids::SANDSTORM_CRASHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sandstorm Crasher: Trample
// You may exert this creature as it attacks. When you do, create a tapped and attacking token that's a copy of target creature you control. Sacrifice the token at the beginning of the next end step. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SANDSTORM_CRASHER,
        "Sandstorm Crasher",
        "{3}{R}",
        &["Minotaur", "Berserker", "Wizard"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::CreateTokenCopies { attached_to: None,
                    of: Objects::Target(0),
                    count: Amount::Fixed(1),
                    extra: vec![],
                    extra_subtypes: vec![],
                    player: None,
                    except: Default::default(),
                    tapped: true,
                }
                .named("created"),
                // Rule 508.4: it enters attacking.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
                at_next_end_step(Effect::sacrifice(Objects::named("created"))),
            ]),
        )
        .with_text("When you do, create a tapped and attacking token that's a copy of target creature you control. Sacrifice the token at the beginning of the next end step."),
    )
}
