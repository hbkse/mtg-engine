use crate::ids::CUTTHROAT_MANEUVER;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Cutthroat Maneuver: Up to two target creatures each get +1/+1 and gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CUTTHROAT_MANEUVER, "Cutthroat Maneuver", "{3}{B}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(1),
            },
            Effect::gain_keyword(Objects::EachTarget, Keyword::Lifelink),
        ]),
    )
}
