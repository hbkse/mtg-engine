use crate::helpers::*;
use crate::ids::INQUISITORIAL_ROSETTE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Inquisitorial Rosette: Inquisition Agents — Whenever equipped creature attacks, create a 2/2 white Astartes Warrior creature token with vigilance that's attacking. Then attacking creatures gain menace until end of turn.
// Equip {3} ({3}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(INQUISITORIAL_ROSETTE, "Inquisitorial Rosette", "{2}", "{3}")
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens(token("40k", token_ids::ASTARTES_WARRIOR_2_2_WHITE), 1)
                        .named("created"),
                    // Rule 508.4.
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                    Effect::gain_keyword(
                        Objects::Matching(ObjectFilter::creature().attacking()),
                        Keyword::Menace,
                    ),
                ]),
            )
            .with_text("Inquisition Agents — Whenever equipped creature attacks, create a 2/2 white Astartes Warrior creature token with vigilance that's attacking. Then attacking creatures gain menace until end of turn."),
        )
}
