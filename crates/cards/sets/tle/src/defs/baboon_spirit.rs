use crate::helpers::*;
use crate::ids::BABOON_SPIRIT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Baboon Spirit: Whenever another nontoken Spirit you control enters, create a 1/1 colorless Spirit creature token with "This token can't block or be blocked by non-Spirit creatures."
// {3}{U}: Exile another target creature you control. Return it to the battlefield under its owner's control at the beginning of the next end step.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BABOON_SPIRIT,
        "Baboon Spirit",
        "{2}{U}",
        &["Monkey", "Spirit"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .subtype("Spirit")
                    .you_control()
                    .other()
                    .token(false),
            ),
            vec![],
            Effect::create_tokens(
                token("tla", token_ids::SPIRIT_1_1_COLORLESS_THIS_TOKEN_CANT_BLOCK),
                1,
            ),
        )
        .with_text("Whenever another nontoken Spirit you control enters, create a 1/1 colorless Spirit creature token with \"This token can't block or be blocked by non-Spirit creatures.\""),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{U}")],
            vec![TargetSpec::creature().you_control().other()],
            Effect::seq(vec![
                Effect::exile(Objects::Target(0)).named("exiled"),
                // Rule 603.7c: the exiled card, fixed now.
                at_next_end_step(Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }),
            ]),
        )
        .with_text("{3}{U}: Exile another target creature you control. Return it to the battlefield under its owner's control at the beginning of the next end step."),
    )
}
