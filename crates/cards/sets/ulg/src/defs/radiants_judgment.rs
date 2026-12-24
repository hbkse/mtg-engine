use crate::ids::RADIANTS_JUDGMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Radiant's Judgment: Destroy target creature with power 4 or greater.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(RADIANTS_JUDGMENT, "Radiant's Judgment", "{2}{W}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::Destroy(Objects::Target(0)),
        )
}
