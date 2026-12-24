use crate::helpers::*;
use crate::ids::LOVESTRUCK_BEAST_HEARTS_DESIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Lovestruck Beast: This creature can't attack unless you control a 1/1 creature.
// // Heart's Desire: Create a 1/1 white Human creature token. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    let one_one = ObjectFilter::creature()
        .min_power(1)
        .max_power(1)
        .min_toughness(1)
        .max_toughness(1);
    CardDefinition::creature(
        LOVESTRUCK_BEAST_HEARTS_DESIRE,
        "Lovestruck Beast",
        "{2}{G}",
        &["Beast", "Noble"],
        5,
        5,
    )
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(control_at_least(one_one, 1))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantAttack,
        },
    ))
    .with_adventure(
        CardDefinition::sorcery(LOVESTRUCK_BEAST_HEARTS_DESIRE, "Heart's Desire", "{G}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![],
                Effect::create_tokens(token("eld", token_ids::HUMAN_1_1_WHITE), 1),
            ),
    )
}
