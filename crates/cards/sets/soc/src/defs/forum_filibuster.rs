use crate::helpers::*;
use crate::ids::FORUM_FILIBUSTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Forum Filibuster: At the beginning of your upkeep, create a 2/1 white and black Inkling creature token with flying. When you do, return up to one target Aura or Equipment card from your graveyard to the battlefield attached to that token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORUM_FILIBUSTER, "Forum Filibuster", "{3}{W}{W}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("soc", token_ids::INKLING_2_1_WHITE_BLACK), 1)
                    .named("created"),
                // Rule 603.12: "when you do", if a token was created.
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::named("created"),
                        n: 1,
                    },
                    Effect::ReflexiveTrigger {
                        targets: vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .you_control()
                                .subtype("Aura")
                                .subtype("Equipment"),
                        )
                        .optional()],
                        effect: Box::new(Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            tapped: false,
                            counters: vec![],
                            under: None,
                            attached_to: Some(Objects::named("created")),
                        }),
                    },
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, create a 2/1 white and black Inkling creature token with flying. When you do, return up to one target Aura or Equipment card from your graveyard to the battlefield attached to that token."),
    )
}
