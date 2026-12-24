use crate::helpers::*;
use crate::ids::BILE_URCHIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::TargetSpec;

// Bile Urchin: Sacrifice this creature: Target player loses 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BILE_URCHIN, "Bile Urchin", "{B}", &["Spirit"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::player()],
            lose(1, PlayerRef::Target(0)),
        )
        .with_text("Sacrifice this creature: Target player loses 1 life."),
    )
}
