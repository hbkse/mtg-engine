use crate::ids::COORDINATED_ASSAULT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Coordinated Assault: Up to two target creatures each get +1/+0 and gain first strike until end of turn. (They deal combat damage before creatures without first strike.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(COORDINATED_ASSAULT, "Coordinated Assault", "{R}").spell(
        vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::EachTarget,
                power: Amount::Fixed(1),
                toughness: Amount::Fixed(0),
            },
            Effect::gain_keyword(Objects::EachTarget, Keyword::FirstStrike),
        ]),
    )
}
