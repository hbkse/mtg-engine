use crate::helpers::*;
use crate::ids::GAEAS_GIFT;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gaea's Gift: Put a +1/+1 counter on target creature you control. It gains reach, trample, hexproof, and indestructible until end of turn. (It can't be the target of spells or abilities your opponents control. Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    let gain = |k| Effect::gain_keyword(Objects::Target(0), k);
    CardDefinition::instant(GAEAS_GIFT, "Gaea's Gift", "{1}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::seq(vec![
            plus_one_counter(Objects::Target(0)),
            gain(Keyword::Reach),
            gain(Keyword::Trample),
            gain(Keyword::Hexproof),
            gain(Keyword::Indestructible),
        ]),
    )
}
