use crate::helpers::*;
use crate::ids::LUCK_BOBBLEHEAD;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::EventPredicate;
use mtg_engine_core::target::ObjectFilter;

// Luck Bobblehead: {T}: Add one mana of any color.
// {1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped Treasure token for each even result. If you rolled 6 exactly seven times, you win the game.
pub fn card() -> CardDefinition {
    let bobbleheads = count(
        ObjectFilter::permanent()
            .subtype("Bobblehead")
            .you_control(),
    );
    let sixes = Amount::dice_rolled(vec![
        EventPredicate::AmountAtLeast(6),
        EventPredicate::AmountAtMost(6),
    ]);
    CardDefinition::artifact(LUCK_BOBBLEHEAD, "Luck Bobblehead", "{3}")
        .with_subtypes(&["Bobblehead"])
        .with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::roll_dice(bobbleheads, 6),
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("pip", token_ids::TREASURE),
                        Amount::dice_rolled(vec![EventPredicate::AmountEven]),
                    )
                    .tapped(),
                    Effect::when(
                        Condition::AmountEquals { amount: sixes, n: 7 },
                        Effect::win_the_game(),
                    ),
                ]),
            )
            .with_text("{1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped Treasure token for each even result. If you rolled 6 exactly seven times, you win the game."),
        )
}
