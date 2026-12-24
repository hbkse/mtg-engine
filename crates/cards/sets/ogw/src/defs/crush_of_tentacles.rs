use crate::helpers::*;
use crate::ids::CRUSH_OF_TENTACLES;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Crush of Tentacles: Surge {3}{U}{U} (You may cast this spell for its surge cost if you or a teammate has cast another spell this turn.)
// Return all nonland permanents to their owners' hands. If this spell's surge cost was paid, create an 8/8 blue Octopus creature token.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CRUSH_OF_TENTACLES, "Crush of Tentacles", "{4}{U}{U}")
        .with_ability(Ability::surge("{3}{U}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Matching(nonland_permanent())),
                Effect::when(
                    Condition::surge_cost_paid(),
                    Effect::create_tokens(token("ogw", token_ids::OCTOPUS), 1),
                ),
            ]),
        )
}
