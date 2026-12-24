use crate::ids::AURA_THIEF;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Aura Thief: Flying
// When this creature dies, you gain control of all enchantments. (You don't get to move Auras.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(AURA_THIEF, "Aura Thief", "{3}{U}", &["Illusion"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::this_dies(),
                vec![],
                Effect::GainControl {
                    what: Objects::Matching(
                        ObjectFilter::permanent().with_type(CardType::Enchantment),
                    ),
                    player: PlayerRef::Controller,
                    until_end_of_turn: false,
                },
            )
            .with_text("When this creature dies, you gain control of all enchantments."),
        )
}
