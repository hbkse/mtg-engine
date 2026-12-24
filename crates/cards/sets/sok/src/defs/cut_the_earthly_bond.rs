use crate::ids::CUT_THE_EARTHLY_BOND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Cut the Earthly Bond: Return target enchanted permanent to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CUT_THE_EARTHLY_BOND, "Cut the Earthly Bond", "{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().enchanted(true),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
}
