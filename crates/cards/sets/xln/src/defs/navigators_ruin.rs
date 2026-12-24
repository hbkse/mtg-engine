use crate::ids::NAVIGATORS_RUIN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Navigator's Ruin: Raid — At the beginning of your end step, if you attacked this turn, target opponent mills four cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(NAVIGATORS_RUIN, "Navigator's Ruin", "{2}{U}").with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::you_attacked_this_turn(),
            vec![TargetSpec::opponent()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(4),
            },
        )
        .with_text("Raid — At the beginning of your end step, if you attacked this turn, target opponent mills four cards."),
    )
}
