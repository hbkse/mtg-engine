use crate::ids::ELVEN_PALISADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Elven Palisade: Sacrifice a Forest: Target attacking creature gets -3/-0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELVEN_PALISADE, "Elven Palisade", "{G}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeMatching(
                ObjectFilter::permanent().subtype("Forest").you_control(),
            )],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::pump(Objects::Target(0), -3, 0),
        )
        .with_text("Sacrifice a Forest: Target attacking creature gets -3/-0 until end of turn."),
    )
}
