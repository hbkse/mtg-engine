use crate::helpers::*;
use crate::ids::WALL_OF_FIRE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Wall of Fire: Defender. {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_FIRE, "Wall of Fire", "{1}{R}{R}", &["Wall"], 0, 5)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{R}")],
                vec![],
                Effect::Pump {
                    what: Objects::This,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
            )
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
        )
}
