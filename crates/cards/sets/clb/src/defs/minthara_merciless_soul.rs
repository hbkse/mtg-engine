use crate::helpers::*;
use crate::ids::MINTHARA_MERCILESS_SOUL;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Minthara, Merciless Soul: Minthara has ward {X}, where X is the number of experience counters you have.
// At the beginning of your end step, if a permanent you controlled left the battlefield this turn, you get an experience counter.
// Creatures you control get +1/+0 for each experience counter you have.
pub fn card() -> CardDefinition {
    let experience = || CounterKind::Named("experience".into());
    let experience_counters = || Amount::PlayerCounters(PlayerRef::Controller, experience());
    CardDefinition::creature(MINTHARA_MERCILESS_SOUL, "Minthara, Merciless Soul", "{2}{W}{B}", &["Elf", "Cleric"], 2, 2)
        .legendary()
        .with_ability(
            Ability::ward_with(
                ResolutionCost::ManaAmount {
                    amount: experience_counters(),
                },
                "",
            )
            .with_text("Minthara has ward {X}, where X is the number of experience counters you have."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                revolt(),
                vec![],
                Effect::player_counters(PlayerRef::Controller, experience(), 1),
            )
            .with_text("At the beginning of your end step, if a permanent you controlled left the battlefield this turn, you get an experience counter."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: experience_counters(),
            toughness: Amount::Fixed(0),
        }))
}
