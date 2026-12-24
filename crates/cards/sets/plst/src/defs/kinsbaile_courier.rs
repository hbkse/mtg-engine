use crate::helpers::*;
use crate::ids::KINSBAILE_COURIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Kinsbaile Courier: When this creature enters, put a +1/+1 counter on target creature.
// Encore {2}{W} ({2}{W}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KINSBAILE_COURIER,
        "Kinsbaile Courier",
        "{2}{W}",
        &["Kithkin", "Soldier"],
        2,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            plus_one_counter_on(Objects::Target(0)),
        )
        .with_text("When this creature enters, put a +1/+1 counter on target creature."),
    )
    .with_ability(Ability::encore("{2}{W}"))
}
