use crate::helpers::*;
use crate::ids::MIRRORWOOD_TREEFOLK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Mirrorwood Treefolk: {2}{R}{W}: The next time damage would be dealt to this creature this turn, that damage is dealt to any target instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRRORWOOD_TREEFOLK, "Mirrorwood Treefolk", "{3}{G}", &["Treefolk"], 2, 4).with_ability(
        Ability::activated(
            vec![mana("{2}{R}{W}")],
            vec![TargetSpec::any_target()],
            // Rule 614.9: all the damage dealt to it at that time (ruling).
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .next_time()
                .redirect_to(DamageTo::Target(0))
                .effect(),
        )
        .with_text("{2}{R}{W}: The next time damage would be dealt to this creature this turn, that damage is dealt to any target instead."),
    )
}
