use crate::ids::TAMIYOS_SAFEKEEPING;
use mtg_engine_core::ability::Keyword::{Hexproof, Indestructible};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tamiyo's Safekeeping: Target permanent you control gains hexproof and indestructible until end of turn. You gain 2 life. (A permanent with hexproof and indestructible can't be the target of spells or abilities your opponents control. Damage and effects that say "destroy" don't destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(TAMIYOS_SAFEKEEPING, "Tamiyo's Safekeeping", "{G}").spell(
        vec![TargetSpec::object(ObjectFilter::permanent().you_control())],
        Effect::seq(vec![
            Effect::gain_keyword(Objects::Target(0), Hexproof),
            Effect::gain_keyword(Objects::Target(0), Indestructible),
            Effect::gain_life(2),
        ]),
    )
}
