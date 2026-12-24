use crate::helpers::*;
use crate::ids::PYROMANCERS_GOGGLES;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{Color, ManaRider, ManaType::*};

// Pyromancer's Goggles: {T}: Add {R}. When that mana is spent to cast a red instant or sorcery spell, copy that spell and you may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PYROMANCERS_GOGGLES, "Pyromancer's Goggles", "{5}")
        .legendary()
        .with_ability(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![Red]),
            restriction: None,
            rider: Some(ManaRider::CopySpell {
                spells: instant_or_sorcery_spell().color(Color::Red),
            }),
            persistent: false,
        }))
}
