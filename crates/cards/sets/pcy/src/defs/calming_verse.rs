use crate::helpers::*;
use crate::ids::CALMING_VERSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Calming Verse: Destroy all enchantments you don't control. Then if you control an untapped land, destroy all enchantments you control.
pub fn card() -> CardDefinition {
    let enchantment = || ObjectFilter::permanent().with_type(CardType::Enchantment);
    CardDefinition::sorcery(CALMING_VERSE, "Calming Verse", "{3}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Destroy(Objects::Matching(enchantment().opponent_controls())),
            Effect::If {
                condition: you_control_one(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .tapped(false),
                ),
                then: Box::new(Effect::Destroy(Objects::Matching(
                    enchantment().you_control(),
                ))),
                otherwise: None,
            },
        ]),
    )
}
