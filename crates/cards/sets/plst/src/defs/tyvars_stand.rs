use crate::ids::TYVARS_STAND;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Tyvar's Stand: Target creature you control gets +X/+X and gains hexproof and indestructible until end of turn. (It can't be the target of spells or abilities your opponents control. Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TYVARS_STAND, "Tyvar's Stand", "{X}{G}").spell(
        vec![TargetSpec::creature().you_control()],
        Effect::seq(vec![
            Effect::Pump {
                what: Objects::Target(0),
                power: Amount::X,
                toughness: Amount::X,
            },
            Effect::gain_keyword(Objects::Target(0), Keyword::Hexproof),
            Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
        ]),
    )
}
