use crate::helpers::*;
use crate::ids::KESSIG_CAGEBREAKERS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kessig Cagebreakers: Whenever this creature attacks, create a 2/2 green Wolf creature token that's tapped and attacking for each creature card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KESSIG_CAGEBREAKERS, "Kessig Cagebreakers", "{4}{G}", &["Human", "Rogue"], 3, 4)
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("isd", token_ids::WOLF_2_2_GREEN),
                        count(creature_card_in_your_graveyard()),
                    )
                    .tokens_tapped().named("created"),
                    Effect::PutIntoCombatAttacking(Objects::named("created")),
                ]),
            )
            .with_text("Whenever this creature attacks, create a 2/2 green Wolf creature token that's tapped and attacking for each creature card in your graveyard."),
        )
}
