use crate::ids::ELECTRODUPLICATE;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Electroduplicate: Create a token that's a copy of target creature you control, except it has haste and "At the beginning of the end step, sacrifice this token." Flashback {2}{R}{R}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELECTRODUPLICATE, "Electroduplicate", "{2}{R}")
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: haste_and_sacrifice_at_end(),
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
        )
        .with_ability(Ability::flashback("{2}{R}{R}"))
}

/// "... gains haste. Sacrifice it at the beginning of the next end step."
fn haste_and_sacrifice_at_end() -> Vec<Ability> {
    vec![
        Ability::Keyword(Haste),
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::sacrifice(Objects::This),
        ),
    ]
}
