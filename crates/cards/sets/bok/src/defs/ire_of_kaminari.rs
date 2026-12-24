use crate::helpers::*;
use crate::ids::IRE_OF_KAMINARI;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::DamageTo;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Ire of Kaminari: Ire of Kaminari deals damage to any target equal to the number of Arcane cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(IRE_OF_KAMINARI, "Ire of Kaminari", "{3}{R}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: count(
                    ObjectFilter::card_in_graveyard()
                        .subtype("Arcane")
                        .you_own(),
                ),
            },
        )
}
