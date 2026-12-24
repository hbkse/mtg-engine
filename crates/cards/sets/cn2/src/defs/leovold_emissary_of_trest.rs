use crate::helpers::*;
use crate::ids::LEOVOLD_EMISSARY_OF_TREST;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Leovold, Emissary of Trest: Each opponent can't draw more than one card each turn.
// Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEOVOLD_EMISSARY_OF_TREST,
        "Leovold, Emissary of Trest",
        "{B}{G}{U}",
        &["Elf", "Advisor"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::cant_draw_more_than(
        Who::Opponent,
        1,
    )))
    .with_ability(
        Ability::triggered(
            // Once for you and once for each permanent.
            Trigger::AnyOf(vec![
                Trigger::targeted(ObjectFilter::permanent().you_control(), Who::Opponent),
                Trigger::On(
                    EventFilter::new(EventKind::Targeted)
                        .with(EventPredicate::TargetPlayer(Who::You))
                        .by(Who::Opponent),
                ),
            ]),
            vec![],
            may(Effect::draw(1)),
        )
        .with_text("Whenever you or a permanent you control becomes the target of a spell or ability an opponent controls, you may draw a card."),
    )
}
