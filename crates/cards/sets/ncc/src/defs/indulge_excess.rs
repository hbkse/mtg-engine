use crate::helpers::*;
use crate::ids::INDULGE_EXCESS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate, Window};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{EventRole, ObjectFilter};

// Indulge // Excess
// Indulge ({2}{R}, Sorcery): Whenever a creature you control attacks this turn, create a 1/1 green and white Citizen creature token that's tapped and attacking.
// Excess ({1}{R}, Sorcery): Aftermath (Cast this spell only from your graveyard. Then exile it.) Create a Treasure token for each creature you controlled that dealt combat damage to a player this turn.
pub fn card() -> CardDefinition {
    let id = INDULGE_EXCESS;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::sorcery(id.clone(), "Indulge", "{2}{R}").spell(
            vec![],
            // Rule 603.7b: a delayed trigger that lasts this turn.
            Effect::delayed(
                DelayedAt::WheneverThisTurn(Box::new(Trigger::attacks(creatures_you_control()))),
                Effect::seq(vec![
                    Effect::create_tokens(token("ncc", token_ids::CITIZEN_1_1_WHITE_GREEN), 1)
                        .tapped()
                        .named("created"),
                    // Rule 508.4: it enters attacking.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]),
            ),
        ),
        CardDefinition::sorcery(id, "Excess", "{1}{R}")
            .with_ability(Ability::aftermath())
            .spell(
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("ncc", token_ids::TREASURE),
                    // Each creature once, as it dealt the damage, whoever
                    // controls it now.
                    Amount::CountDistinct {
                        event: EventFilter::player_dealt_damage(Who::Any, Some(true))
                            .source(ObjectFilter::creature())
                            .with(EventPredicate::SourceControlledThen(Who::You)),
                        window: Window::ThisTurn,
                        role: EventRole::Source,
                    },
                ),
            ),
    )
}
