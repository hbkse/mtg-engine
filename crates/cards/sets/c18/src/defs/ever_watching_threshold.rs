use crate::helpers::*;
use crate::ids::EVER_WATCHING_THRESHOLD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Ever-Watching Threshold: Whenever an opponent attacks, if they attacked you and/or a planeswalker you control, draw a card.
pub fn card() -> CardDefinition {
    // The opponent's attack declaration, with an attacker attacking you or a
    // planeswalker you control: once however many there are (the ruling).
    let attack = || {
        EventFilter::attacked(Who::Opponent).with(EventPredicate::ObjectsAtLeast {
            filter: ObjectFilter::creature().attacking_you_or_your_planeswalker(),
            n: 1,
        })
    };
    CardDefinition::enchantment(EVER_WATCHING_THRESHOLD, "Ever-Watching Threshold", "{2}{U}").with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution
        // against the same declaration (this combat's).
        Ability::triggered_if(
            Trigger::On(attack()),
            Condition::Happened {
                event: attack(),
                window: Window::ThisCombat,
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever an opponent attacks, if they attacked you and/or a planeswalker you control, draw a card."),
    )
}
