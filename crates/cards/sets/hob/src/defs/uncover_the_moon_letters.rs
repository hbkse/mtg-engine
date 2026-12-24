use crate::helpers::*;
use crate::ids::UNCOVER_THE_MOON_LETTERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Uncover the Moon-Letters: Whenever you cast a noncreature spell, you may draw X cards, where X is the amount of mana spent to cast that spell. If you do, discard two cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(
        UNCOVER_THE_MOON_LETTERS,
        "Uncover the Moon-Letters",
        "{3}{U}",
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(noncreature_spell()),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: mana_spent_on(Objects::Triggering),
                    },
                    discard(2),
                ])),
            },
        )
        .with_text("Whenever you cast a noncreature spell, you may draw X cards, where X is the amount of mana spent to cast that spell. If you do, discard two cards."),
    )
}
