use crate::helpers::*;
use crate::ids::INEXORABLE_BLOB;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Inexorable Blob: Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, create a 3/3 green Ooze creature token that's tapped and attacking.
pub fn card() -> CardDefinition {
    CardDefinition::creature(INEXORABLE_BLOB, "Inexorable Blob", "{2}{G}", &["Ooze"], 3, 3)
        .with_ability(
            Ability::triggered_if(
                Trigger::this_attacks(),
                delirium(),
                vec![],
                Effect::seq(vec![
                    Effect::CreateTokens {
                        player: PlayerRef::Controller,
                        token: Box::new(token("soi", token_ids::OOZE_3_3_GREEN)),
                        count: 1.into(),
                        tapped: true,
                        counters: vec![],
                        attached_to: None,
                    }.named("created"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]),
            )
            .with_text("Delirium — Whenever this creature attacks, if there are four or more card types among cards in your graveyard, create a 3/3 green Ooze creature token that's tapped and attacking."),
        )
}
