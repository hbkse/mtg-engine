use crate::helpers::*;
use crate::ids::CHARNEL_TROLL;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Trample, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Charnel Troll: Trample
// At the beginning of your upkeep, exile a creature card from your graveyard. If you do, put a +1/+1 counter on this creature. Otherwise, sacrifice it.
// {B}{G}, Discard a creature card: Put a +1/+1 counter on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHARNEL_TROLL, "Charnel Troll", "{1}{B}{G}", &["Troll"], 4, 4)
        .with_keywords(&[Trample])
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                // You can't choose not to exile a creature card if you have one.
                Effect::if_else(
                    Condition::AmountAtLeast {
                        amount: count(creature_card_in_your_graveyard()),
                        n: 1,
                    },
                    Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Controller,
                            creature_card_in_your_graveyard(),
                            1,
                        ).named("chosen"),
                        Effect::exile(Objects::named("chosen")),
                        plus_one_counter(Objects::This),
                    ]),
                    Effect::sacrifice(Objects::This),
                ),
            )
            .with_text("At the beginning of your upkeep, exile a creature card from your graveyard. If you do, put a +1/+1 counter on this creature. Otherwise, sacrifice it."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{B}{G}"),
                    Cost::DiscardMatching(ObjectFilter::card_in_hand().with_type(CardType::Creature)),
                ],
                vec![],
                plus_one_counter(Objects::This),
            )
            .with_text("{B}{G}, Discard a creature card: Put a +1/+1 counter on this creature."),
        )
}
