use crate::helpers::*;
use crate::ids::DYING_TO_SERVE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;

// Dying to Serve: Whenever you discard one or more cards, create a tapped 2/2 black Zombie creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DYING_TO_SERVE, "Dying to Serve", "{2}{B}").with_ability(
        Ability::triggered_once_per_turn(
            Trigger::OneOrMore(EventFilter::discarded(Who::You)),
            vec![],
            Effect::create_tokens(token("vow", token_ids::ZOMBIE_2_2_BLACK), 1).tokens_tapped(),
        )
        .with_text("Whenever you discard one or more cards, create a tapped 2/2 black Zombie creature token. This ability triggers only once each turn."),
    )
}
