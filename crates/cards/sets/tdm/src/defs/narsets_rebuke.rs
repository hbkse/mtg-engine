use crate::helpers::*;
use crate::ids::NARSETS_REBUKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::target::TargetSpec;

// Narset's Rebuke: Narset's Rebuke deals 5 damage to target creature. Add {U}{R}{W}. If that creature would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(NARSETS_REBUKE, "Narset's Rebuke", "{4}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            Effect::produce(ManaProduce::Fixed(vec![Blue, Red, White])),
            exile_instead_of_dying(0),
        ]),
    )
}
