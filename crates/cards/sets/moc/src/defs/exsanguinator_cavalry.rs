use crate::helpers::*;
use crate::ids::EXSANGUINATOR_CAVALRY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Exsanguinator Cavalry: Menace, lifelink
// Whenever a Knight you control deals combat damage to a player, put a +1/+1 counter on that creature and create a Blood token. (It's an artifact with "{1}, {T}, Discard a card, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXSANGUINATOR_CAVALRY,
        "Exsanguinator Cavalry",
        "{2}{B}",
        &["Vampire", "Knight"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Menace, Keyword::Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::permanent().subtype("Knight").you_control(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                plus_one(Objects::Triggering, 1),
                create_blood(Amount::Fixed(1)),
            ]),
        )
        .with_text("Whenever a Knight you control deals combat damage to a player, put a +1/+1 counter on that creature and create a Blood token."),
    )
}
