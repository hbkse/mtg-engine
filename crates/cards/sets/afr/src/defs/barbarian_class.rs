use crate::helpers::*;
use crate::ids::BARBARIAN_CLASS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Barbarian Class: (Gain the next level as a sorcery to add its ability.)
// If you would roll one or more dice, instead roll that many dice plus one and ignore the lowest roll.
// {1}{R}: Level 2
// Whenever you roll one or more dice, target creature you control gets +2/+0 and gains menace until end of turn.
// {2}{R}: Level 3
// Creatures you control have haste.
pub fn card() -> CardDefinition {
    CardDefinition::class(BARBARIAN_CLASS, "Barbarian Class", "{R}")
        // Rules 614.1a / 706.6.
        .with_ability(Ability::Static(StaticAbility::RollExtraDie { who: Who::You, ignoring: Default::default(), next_time: false }))
        .class_level(
            2,
            "{1}{R}",
            vec![
                Ability::triggered(
                    Trigger::rolls_dice(Who::You),
                    vec![TargetSpec::object(creatures_you_control())],
                    Effect::seq(vec![
                        Effect::pump(0, 2, 0),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
                    ]),
                )
                .with_text("Whenever you roll one or more dice, target creature you control gets +2/+0 and gains menace until end of turn."),
            ],
        )
        .class_level(
            3,
            "{2}{R}",
            vec![Ability::grant(creatures_you_control(), Keyword::Haste)],
        )
}
