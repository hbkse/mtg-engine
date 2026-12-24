use crate::helpers::*;
use crate::ids::YSHTOLA_NIGHTS_BLESSED;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::turn::Step;

// Y'shtola, Night's Blessed: Vigilance
// At the beginning of each end step, if a player lost 4 or more life this turn, you draw a card.
// Whenever you cast a noncreature spell with mana value 3 or greater, Y'shtola deals 2 damage to each opponent and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(YSHTOLA_NIGHTS_BLESSED, "Y'shtola, Night's Blessed", "{1}{W}{U}{B}", &["Cat", "Warlock"], 2, 4)
        .legendary()
        .with_keywords(&[Keyword::Vigilance])
        .with_ability(
            // Rule 603.4: checked as the end step begins and as it resolves.
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::ForAnyPlayer {
                    players: PlayerRef::EachPlayer,
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: Amount::SumEvents {
                            event: EventFilter::new(EventKind::LifeLost)
                                .with(EventPredicate::PlayerIs(PlayerRef::ThatPlayer)),
                            window: Window::ThisTurn,
                        },
                        n: 4,
                    }),
                },
                vec![],
                Effect::draw(1),
            )
            .with_text("At the beginning of each end step, if a player lost 4 or more life this turn, you draw a card."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(noncreature_spell().min_mana_value(3)),
                vec![],
                Effect::seq(vec![damage_each_opponent(2), Effect::gain_life(2)]),
            )
            .with_text("Whenever you cast a noncreature spell with mana value 3 or greater, Y'shtola deals 2 damage to each opponent and you gain 2 life."),
        )
}
