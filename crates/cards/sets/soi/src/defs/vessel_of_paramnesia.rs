use crate::helpers::*;
use crate::ids::VESSEL_OF_PARAMNESIA;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Vessel of Paramnesia: {U}, Sacrifice this enchantment: Target player mills three cards. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VESSEL_OF_PARAMNESIA, "Vessel of Paramnesia", "{1}{U}")
        .with_ability(
            Ability::activated(
                vec![mana("{U}"), Cost::SacrificeThis],
                vec![TargetSpec::player()],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Target(0),
                        count: Amount::Fixed(3),
                    },
                    Effect::draw(1),
                ]),
            )
            .with_text(
                "{U}, Sacrifice this enchantment: Target player mills three cards. Draw a card.",
            ),
        )
}
