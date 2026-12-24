use crate::helpers::*;
use crate::ids::KICKOFF_CELEBRATIONS;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Kickoff Celebrations: Start your engines! (If you have no speed, it starts at 1. It increases once on each of your turns when an opponent loses life. Max speed is 4.)
// When this enchantment enters, you may discard a card. If you do, draw two cards.
// Max speed — Sacrifice this enchantment: Creatures and Vehicles you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(KICKOFF_CELEBRATIONS, "Kickoff Celebrations", "{1}{R}")
        .with_ability(Ability::start_your_engines())
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Discard { count: 1 },
                    then: Some(Box::new(Effect::draw(2))),
                    otherwise: None,
                },
            )
            .with_text("When this enchantment enters, you may discard a card. If you do, draw two cards."),
        )
        .with_ability(Ability::max_speed(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![],
                Effect::gain_keyword(
                    Objects::Matching(creature_or_vehicle().you_control()),
                    Keyword::Haste,
                ),
            )
            .with_text("Max speed — Sacrifice this enchantment: Creatures and Vehicles you control gain haste until end of turn."),
        ))
}
