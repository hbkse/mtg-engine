use crate::helpers::*;
use crate::ids::BITTER_REUNION;
use mtg_engine_core::ability::Keyword::Haste;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};

// Bitter Reunion: When this enchantment enters, you may discard a card. If you do, draw two cards.
// {1}, Sacrifice this enchantment: Creatures you control gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BITTER_REUNION, "Bitter Reunion", "{1}{R}")
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(2))),
                otherwise: None,
            })
            .with_text("When this enchantment enters, you may discard a card. If you do, draw two cards."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeThis],
                vec![],
                // Rule 611.2c: only the creatures you control as it resolves.
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Haste),
            )
            .with_text("{1}, Sacrifice this enchantment: Creatures you control gain haste until end of turn."),
        )
}
