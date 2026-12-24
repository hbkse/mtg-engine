use crate::helpers::*;
use crate::ids::{MISHRA_CLAIMED_BY_GIX, MISHRA_LOST_TO_PHYREXIA, PHYREXIAN_DRAGON_ENGINE};
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mishra, Claimed by Gix: Whenever you attack, each opponent loses X life and you gain X life, where X is the number of attacking creatures. If Mishra, Claimed by Gix and a creature named Phyrexian Dragon Engine are attacking, and you both own and control them, exile them, then meld them into Mishra, Lost to Phyrexia. It enters tapped and attacking.
pub fn card() -> CardDefinition {
    let x = count(ObjectFilter::creature().attacking());
    let engine = || {
        ObjectFilter::creature()
            .named("Phyrexian Dragon Engine")
            .attacking()
    };
    CardDefinition::creature(
        MISHRA_CLAIMED_BY_GIX,
        "Mishra, Claimed by Gix",
        "{2}{B}{R}",
        &["Phyrexian", "Human", "Artificer"],
        3,
        5,
    )
    .legendary()
    .melds_with(PHYREXIAN_DRAGON_ENGINE, MISHRA_LOST_TO_PHYREXIA)
    .with_ability(
        Ability::triggered(
            Trigger::attack(Who::You, 1),
            vec![],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: x.clone(),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: x,
                },
                // Rules 701.42a / 713.1a / 508.4: the melded permanent
                // enters tapped and attacking.
                Effect::when(
                    Condition::All(vec![
                        one_exists(ObjectFilter::attached_self().attacking()),
                        you_own_and_control_this_and(engine()),
                    ]),
                    Effect::meld_with_tapped_and_attacking(engine().you_own().you_control()),
                ),
            ]),
        )
        .with_text("Whenever you attack, each opponent loses X life and you gain X life, where X is the number of attacking creatures. If Mishra, Claimed by Gix and a creature named Phyrexian Dragon Engine are attacking, and you both own and control them, exile them, then meld them into Mishra, Lost to Phyrexia. It enters tapped and attacking."),
    )
}
