use crate::helpers::*;
use crate::ids::ABUELO_ANCESTRAL_ECHO;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::TargetSpec;

// Abuelo, Ancestral Echo: Flying, ward {2}
// {1}{W}{U}: Exile another target creature or artifact you control. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ABUELO_ANCESTRAL_ECHO,
        "Abuelo, Ancestral Echo",
        "{1}{W}{U}",
        &["Spirit"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::activated(
            vec![mana("{1}{W}{U}")],
            vec![TargetSpec::object(artifact_or_creature().you_control().other())],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 608.2c: "it" is the card in exile from here on.
                // Rule 603.7c: the exiled card follows the target in the
                // delayed ability's objects.
                Effect::delayed(
                    DelayedAt::NextEndStep,
                    Effect::PutOntoBattlefield {
                        what: Objects::named("exiled"),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    },
                ),
            ]),
        )
        .with_text("{1}{W}{U}: Exile another target creature or artifact you control. Return it to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
