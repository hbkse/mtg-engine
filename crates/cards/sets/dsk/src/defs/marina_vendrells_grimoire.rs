use crate::helpers::*;
use crate::ids::MARINA_VENDRELLS_GRIMOIRE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Marina Vendrell's Grimoire: When Marina Vendrell's Grimoire enters, if you cast it, draw five cards.
// You have no maximum hand size and don't lose the game for having 0 or less life.
// Whenever you gain life, draw that many cards.
// Whenever you lose life, discard that many cards. Then if you have no cards in hand, you lose the game.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        MARINA_VENDRELLS_GRIMOIRE,
        "Marina Vendrell's Grimoire",
        "{5}{U}",
    )
    .with_subtypes(&["Book"])
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::YouCastIt,
            vec![],
            Effect::draw(5),
        )
        .with_text("When Marina Vendrell's Grimoire enters, if you cast it, draw five cards."),
    )
    .with_ability(Ability::Static(StaticAbility::NoMaximumHandSize))
    .with_ability(Ability::Static(StaticAbility::NoLossForZeroLife))
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::EventAmount,
            },
        )
        .with_text("Whenever you gain life, draw that many cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::loses_life(Who::You),
            vec![],
            Effect::seq(vec![
                Effect::Discard {
                    player: PlayerRef::Controller,
                    count: Some(Amount::EventAmount),
                },
                Effect::when(
                    Condition::AmountEquals {
                        amount: count(ObjectFilter::card_in_hand().you_control()),
                        n: 0,
                    },
                    Effect::LoseGame {
                        player: PlayerRef::Controller,
                    },
                ),
            ]),
        )
        .with_text("Whenever you lose life, discard that many cards. Then if you have no cards in hand, you lose the game."),
    )
}
