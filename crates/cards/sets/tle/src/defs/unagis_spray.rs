use crate::helpers::*;
use crate::ids::UNAGIS_SPRAY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Unagi's Spray: Target creature gets -4/-0 until end of turn. If you control a Fish, Octopus, Otter, Seal, Serpent, or Whale, draw a card.
pub fn card() -> CardDefinition {
    let swimmers = ObjectFilter::permanent().with(Predicate::Subtype(strings(&[
        "Fish", "Octopus", "Otter", "Seal", "Serpent", "Whale",
    ])));
    CardDefinition::instant(UNAGIS_SPRAY, "Unagi's Spray", "{U}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::pump(0, -4, 0),
            Effect::when(you_control_one(swimmers), Effect::draw(1)),
        ]),
    )
}
