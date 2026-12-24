use crate::helpers::*;
use crate::ids::WIZENED_MENTOR;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Wizened Mentor: Whenever an opponent activates an ability of a permanent that isn't a mana ability, you create a 1/1 white Zombie creature token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WIZENED_MENTOR, "Wizened Mentor", "{1}{W}", &["Zombie", "Cleric"], 2, 2).with_ability(
        // Rule 602.2a: activating an ability; mana abilities (605) record no
        // activation event.
        Ability::triggered_once_per_turn(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::Opponent)
                    .source(ObjectFilter::permanent()),
            ),
            vec![],
            Effect::create_tokens(token("drc", token_ids::ZOMBIE_1_1_WHITE), 1),
        )
        .with_text("Whenever an opponent activates an ability of a permanent that isn't a mana ability, you create a 1/1 white Zombie creature token. This ability triggers only once each turn."),
    )
}
