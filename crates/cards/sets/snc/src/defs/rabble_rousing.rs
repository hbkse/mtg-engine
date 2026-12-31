use crate::helpers::*;
use crate::ids::RABBLE_ROUSING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Rabble Rousing: Hideaway 5 (When this enchantment enters, look at the top five cards of your library, exile one face down, then put the rest on the bottom in a random order.)
// Whenever you attack with one or more creatures, create that many 1/1 green and white Citizen creature tokens. Then if you control ten or more creatures, you may play the exiled card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RABBLE_ROUSING, "Rabble Rousing", "{4}{W}")
        .with_ability(Ability::hideaway(5))
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::seq(vec![
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN),
                        Amount::EventAmount,
                    ),
                    Effect::when(
                        control_at_least(ObjectFilter::creature(), 10),
Effect::may_play_the_exiled_card(),
                    ),
                ]),
            )
            .with_text("Whenever you attack with one or more creatures, create that many 1/1 green and white Citizen creature tokens. Then if you control ten or more creatures, you may play the exiled card without paying its mana cost."),
        )
}
