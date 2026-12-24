use crate::helpers::*;
use crate::ids::COMMANDERS_SPHERE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Commander's Sphere: {T}: Add one mana of any color in your commander's color identity.
// Sacrifice this artifact: Draw a card.
pub fn card() -> CardDefinition {
    // Rule 903.4f: without a commander it adds no mana (the ruling).
    CardDefinition::artifact(COMMANDERS_SPHERE, "Commander's Sphere", "{3}")
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap],
            Effect::ProduceMana {
                mana: ManaProduce::CommanderColorIdentity,
                restriction: None,
                rider: None,
                persistent: false,
            },
        ))
        .with_ability(
            Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::draw(1))
                .with_text("Sacrifice this artifact: Draw a card."),
        )
}
