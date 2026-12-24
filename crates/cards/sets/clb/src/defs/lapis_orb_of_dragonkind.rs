use crate::helpers::*;
use crate::ids::LAPIS_ORB_OF_DRAGONKIND;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRider, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Lapis Orb of Dragonkind: {T}: Add {U}. When you spend this mana to cast a Dragon creature spell, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LAPIS_ORB_OF_DRAGONKIND, "Lapis Orb of Dragonkind", "{2}{U}")
        .with_ability(tap_mana_ability(
            // Rule 106.6a: a delayed triggered ability with the mana.
            Effect::ProduceMana {
                mana: ManaProduce::Fixed(vec![ManaType::Blue]),
                restriction: None,
                rider: Some(ManaRider::WhenSpent {
                    on_ability: None,
                    spells: ObjectFilter::spell()
                        .with_type(CardType::Creature)
                        .subtype("Dragon"),
                    effect: Box::new(Effect::scry(2)),
                    this_turn: false,
                }),
                persistent: false,
            },
        ))
}
