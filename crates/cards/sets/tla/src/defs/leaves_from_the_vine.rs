use crate::helpers::*;
use crate::ids::LEAVES_FROM_THE_VINE;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Leaves from the Vine: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Mill three cards, then create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// II — Put a +1/+1 counter on each of up to two target creatures you control.
// III — Draw a card if there's a creature or Lesson card in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::saga(LEAVES_FROM_THE_VINE, "Leaves from the Vine", "{1}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::seq(vec![
                    Effect::Mill {
                        player: PlayerRef::Controller,
                        count: Amount::Fixed(3),
                    },
                    Effect::create_tokens(token("tla", token_ids::FOOD), 1),
                ]),
            )
            .with_text("I — Mill three cards, then create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![
                    TargetSpec::creature().you_control().optional(),
                    TargetSpec::creature().you_control().optional(),
                ],
                Effect::seq(vec![plus_counter(0), plus_counter(1)]),
            )
            .with_text("II — Put a +1/+1 counter on each of up to two target creatures you control."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![],
                Effect::when(
                    one_exists(ObjectFilter::card_in_graveyard().you_own().any_of(vec![
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                        ObjectFilter::card_in_graveyard().subtype("Lesson"),
                    ])),
                    Effect::draw(1),
                ),
            )
            .with_text("III — Draw a card if there's a creature or Lesson card in your graveyard."),
        )
}
