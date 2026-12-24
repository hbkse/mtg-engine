use crate::helpers::*;
use crate::ids::RHYS_THE_EVERMORE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Rhys, the Evermore: Flash
// When Rhys enters, another target creature you control gains persist until end of turn. (When it dies, if it had no -1/-1 counters on it, return it to the battlefield under its owner's control with a -1/-1 counter on it.)
// {W}, {T}: Remove any number of counters from target creature you control. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHYS_THE_EVERMORE,
        "Rhys, the Evermore",
        "{1}{W}",
        &["Elf", "Warrior"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control().other()],
            Effect::gain_ability(Objects::Target(0), Ability::persist()),
        )
        .with_text("When Rhys enters, another target creature you control gains persist until end of turn."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::creature().you_control()],
            Effect::remove_up_to_counters(Objects::Target(0), u32::MAX),
        )
        .with_text("{W}, {T}: Remove any number of counters from target creature you control. Activate only as a sorcery."),
    )
}
