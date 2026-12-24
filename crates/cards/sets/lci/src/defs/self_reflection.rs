use crate::ids::SELF_REFLECTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Self-Reflection: Create a token that's a copy of target creature you control. Flashback {3}{U}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SELF_REFLECTION, "Self-Reflection", "{4}{U}{U}")
        .spell(
            vec![TargetSpec::creature().you_control()],
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Target(0),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: Default::default(),
            },
        )
        .with_ability(Ability::flashback("{3}{U}"))
}
