use crate::ids::WATER_WINGS;
use mtg_engine_core::ability::Keyword::{Flying, Hexproof};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Water Wings: Until end of turn, target creature you control has base power and toughness 4/4 and gains flying and hexproof. (It can't be the target of spells or abilities your opponents control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(WATER_WINGS, "Water Wings", "{1}{U}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().you_control())],
        Effect::seq(vec![
            Effect::set_base_power_toughness(
                Objects::Target(0),
                Amount::Fixed(4),
                Amount::Fixed(4),
                true,
            ),
            Effect::gain_keyword(Objects::Target(0), Flying),
            Effect::gain_keyword(Objects::Target(0), Hexproof),
        ]),
    )
}
