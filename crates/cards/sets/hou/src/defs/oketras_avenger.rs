use crate::ids::OKETRAS_AVENGER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::ObjectFilter;
// You may exert this creature as it attacks. When you do, prevent all combat damage that would be dealt to it this turn. (An exerted creature won't untap during your next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OKETRAS_AVENGER,
        "Oketra's Avenger",
        "{1}{W}",
        &["Human", "Warrior"],
        3,
        1,
    )
    .with_ability(Ability::exert_as_it_attacks())
    // Rules 701.43d / 607.2h: the linked "when you do".
    .with_ability(
        Ability::triggered(
            Trigger::exerted_as_it_attacks(),
            vec![],
            DamageShield::to(DamageTo::Each(ObjectFilter::attached_self()))
                .combat()
                .effect(),
        )
        .with_text("When you do, prevent all combat damage that would be dealt to it this turn."),
    )
}
