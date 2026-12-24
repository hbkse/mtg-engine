use crate::ids::SWAT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Swat: Destroy target creature with power 2 or less.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(SWAT, "Swat", "{1}{B}{B}")
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().max_power(2))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_ability(Ability::cycling("{2}"))
}
