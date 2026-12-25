use crate::helpers::*;
use crate::ids::WYLL_BLADE_OF_FRONTIERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wyll, Blade of Frontiers: If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest roll.
// Whenever you roll one or more dice, put a +1/+1 counter on Wyll.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WYLL_BLADE_OF_FRONTIERS,
        "Wyll, Blade of Frontiers",
        "{1}{R}",
        &["Human", "Warlock"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    // Rules 614.1a / 706.6.
    .with_ability(Ability::Static(StaticAbility::RollExtraDie {
        who: Who::You,
        ignoring: Default::default(),
        next_time: false,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::rolls_dice(Who::You),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever you roll one or more dice, put a +1/+1 counter on Wyll."),
    )
}
