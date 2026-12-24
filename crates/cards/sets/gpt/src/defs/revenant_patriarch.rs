use crate::helpers::*;
use crate::ids::REVENANT_PATRIARCH;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Revenant Patriarch: When this creature enters, if {W} was spent to cast it, target player skips their next combat phase.
// This creature can't block.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REVENANT_PATRIARCH,
        "Revenant Patriarch",
        "{4}{B}",
        &["Spirit"],
        4,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::this_enters(),
            spent(ManaType::White),
            vec![TargetSpec::player()],
            Effect::skip_next_combat_phase(PlayerRef::Target(0)),
        )
        .with_text("When this creature enters, if {W} was spent to cast it, target player skips their next combat phase."),
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
}
