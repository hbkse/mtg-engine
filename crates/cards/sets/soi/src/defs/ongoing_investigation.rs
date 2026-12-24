use crate::helpers::*;
use crate::ids::ONGOING_INVESTIGATION;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};

// Ongoing Investigation: Whenever one or more creatures you control deal combat damage to a player, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// {1}{G}, Exile a creature card from your graveyard: Investigate. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ONGOING_INVESTIGATION, "Ongoing Investigation", "{1}{U}")
        .with_ability(
            Ability::triggered(
                Trigger::OneOrMore(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(creatures_you_control())
                        .by(Who::Any)
                        .with(EventPredicate::Combat(true)),
                ),
                vec![],
                Effect::investigate(),
            )
            .with_text("Whenever one or more creatures you control deal combat damage to a player, investigate."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{G}"),
                    Cost::ExileMatching(creature_card_in_your_graveyard()),
                ],
                vec![],
                Effect::seq(vec![Effect::investigate(), Effect::gain_life(2)]),
            )
            .with_text("{1}{G}, Exile a creature card from your graveyard: Investigate. You gain 2 life."),
        )
}
