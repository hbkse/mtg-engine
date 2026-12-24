use crate::ids::EVERETT_K_ROSS_HAPLESS_ATTACHE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Everett K. Ross, Hapless Attaché: Commander creatures you control get +1/+1 and have lifelink.
// Whenever an opponent attacks you with two or more creatures, draw a card.
pub fn card() -> CardDefinition {
    // Rule 903.3: no card is a commander outside a Commander game.
    let commanders = || ObjectFilter::creature().commander().you_control();
    CardDefinition::creature(
        EVERETT_K_ROSS_HAPLESS_ATTACHE,
        "Everett K. Ross, Hapless Attaché",
        "{2}{W}",
        &["Human", "Advisor"],
        1,
        3,
    )
    .legendary()
    .with_ability(Ability::anthem(commanders(), 1, 1))
    .with_ability(Ability::grant(commanders(), Keyword::Lifelink))
    .with_ability(
        Ability::triggered(
            // Two or more of the declared attackers attacking you, not a
            // planeswalker or battle (508.1b).
            Trigger::attack_with(
                Who::Opponent,
                ObjectFilter::creature().attacking_player(ControllerFilter::You),
                2,
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent attacks you with two or more creatures, draw a card."),
    )
}
