use crate::ids::BALIN_LOREMASTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Balin, Loremaster: Storied (If you control three or more artifacts, legendaries, and/or Sagas, you have an enduring story for the rest of the game.)
// Whenever Balin or another Dwarf you control enters, you may discard your hand. Draw X cards, where X is the number of cards discarded this way. If you have an enduring story, Balin deals X damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BALIN_LOREMASTER,
        "Balin, Loremaster",
        "{3}{R}{R}",
        &["Dwarf", "Bard"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::storied())
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::enters(
                    ObjectFilter::permanent()
                        .subtype("Dwarf")
                        .you_control()
                        .other(),
                ),
            ]),
            vec![],
            // Declining discards nothing: X is 0, so nothing is drawn or dealt.
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::Discard {
                        player: PlayerRef::Controller,
                        count: None,
                    }.named("discarded"),
                    Effect::SetX(Amount::named("discarded")),
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::X,
                    },
                    Effect::when(
                        Condition::YouHaveEnduringStory,
                        Effect::DealDamage {
                            from: Objects::This,
                            to: DamageTo::Players(PlayerRef::EachOpponent),
                            amount: Amount::X,
                        },
                    ),
                ])),
            },
        )
        .with_text("Whenever Balin or another Dwarf you control enters, you may discard your hand. Draw X cards, where X is the number of cards discarded this way. If you have an enduring story, Balin deals X damage to each opponent."),
    )
}
