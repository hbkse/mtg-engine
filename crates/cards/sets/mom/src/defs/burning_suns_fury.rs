use crate::ids::BURNING_SUNS_FURY;
use mtg_engine_core::ability::Keyword::{Convoke, Haste};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Burning Sun's Fury: Convoke (Your creatures can help cast this spell. Each creature you tap while casting this spell pays for {1} or one mana of that creature's color.)
// Up to two target creatures each get +2/+0 and gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BURNING_SUNS_FURY, "Burning Sun's Fury", "{1}{R}")
        .with_keywords(&[Convoke])
        .spell(
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::EachTarget, Haste),
            ]),
        )
}
