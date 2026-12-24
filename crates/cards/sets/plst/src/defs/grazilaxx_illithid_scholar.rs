use crate::helpers::*;
use crate::ids::GRAZILAXX_ILLITHID_SCHOLAR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;

// Grazilaxx, Illithid Scholar: Whenever a creature you control becomes blocked, you may return it to its owner's hand.
// Whenever one or more creatures you control deal combat damage to a player, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GRAZILAXX_ILLITHID_SCHOLAR, "Grazilaxx, Illithid Scholar", "{1}{U}{U}", &["Horror"], 3, 2)
    .legendary()
    .with_ability(Ability::triggered(
        Trigger::BecomesBlocked {
            what: creatures_you_control(),
            each_creature: false,
            by: None,
        },
        vec![],
        Effect::Optional { effect: Box::new(Effect::ReturnToHand(Objects::Triggering)) },
    )
    .with_text("Whenever a creature you control becomes blocked, you may return it to its owner's hand."))
    .with_ability(Ability::triggered(
        Trigger::OneOrMore(EventFilter::player_dealt_damage(Who::Any, Some(true)).source(creatures_you_control())),
        vec![],
        Effect::draw(1),
    )
    .with_text("Whenever one or more creatures you control deal combat damage to a player, draw a card."))
}
