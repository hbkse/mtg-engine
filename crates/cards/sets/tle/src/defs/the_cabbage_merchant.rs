use crate::helpers::*;
use crate::ids::THE_CABBAGE_MERCHANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Cabbage Merchant: Whenever an opponent casts a noncreature spell, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Whenever a creature deals combat damage to you, sacrifice a Food token.
// Tap two untapped Foods you control: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_CABBAGE_MERCHANT,
        "The Cabbage Merchant",
        "{2}{G}",
        &["Human", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, noncreature_spell()),
            vec![],
            Effect::create_tokens(token("tla", token_ids::FOOD), 1),
        )
        .with_text("Whenever an opponent casts a noncreature spell, create a Food token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::creature(),
                Some(true),
                DamageRecipient::Player(Who::You),
            ),
            vec![],
            Effect::PlayerSacrifices {
                player: PlayerRef::Controller,
                filter: ObjectFilter::permanent().subtype("Food").token(true),
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a creature deals combat damage to you, sacrifice a Food token."),
    )
    .with_ability(mana_ability(
        vec![Cost::tap_matching(
            ObjectFilter::permanent().subtype("Food").you_control(),
            2,
        )],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
}
