use crate::helpers::*;
use crate::ids::THE_CELESTUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// The Celestus: If it's neither day nor night, it becomes day as The Celestus enters.
// {T}: Add one mana of any color.
// {3}, {T}: If it's night, it becomes day. Otherwise, it becomes night. Activate only as a sorcery.
// Whenever day becomes night or night becomes day, you gain 1 life. You may draw a card. If you do, discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_CELESTUS, "The Celestus", "{3}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
        effect: Box::new(Effect::becomes_day_if_neither()),
    }))
        .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::if_else(
                    Condition::is_night(),
                    Effect::becomes_day(),
                    Effect::becomes_night(),
                ),
            )
            .with_text("{3}, {T}: If it's night, it becomes day. Otherwise, it becomes night. Activate only as a sorcery."),
        )
        .with_ability(Ability::triggered(
        Trigger::day_night_changes(),
        vec![],
        Effect::seq(vec![Effect::gain_life(1), may_draw_then_discard()]),
    )
    .with_text("Whenever day becomes night or night becomes day, you gain 1 life. You may draw a card. If you do, discard a card."))
}
