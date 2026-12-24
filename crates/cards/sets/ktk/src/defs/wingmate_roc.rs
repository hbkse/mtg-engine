use crate::helpers::*;
use crate::ids::WINGMATE_ROC;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wingmate Roc: Flying
// Raid — When this creature enters, if you attacked this turn, create a 3/4 white Bird creature token with flying.
// Whenever this creature attacks, you gain 1 life for each attacking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WINGMATE_ROC, "Wingmate Roc", "{3}{W}{W}", &["Bird"], 3, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            raid_etb(Effect::create_tokens(
                token("ktk", token_ids::BIRD_3_4_WHITE),
                1,
            ))
            .with_text("Raid — When this creature enters, if you attacked this turn, create a 3/4 white Bird creature token with flying."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::GainLife {
                    player: mtg_engine_core::effect::PlayerRef::Controller,
                    amount: count(ObjectFilter::creature().attacking()),
                },
            )
            .with_text("Whenever this creature attacks, you gain 1 life for each attacking creature."),
        )
}
