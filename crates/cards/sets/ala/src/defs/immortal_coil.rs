use crate::ids::IMMORTAL_COIL;
use mtg_engine_core::ability::{Ability, Cost, PreventionAmount, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Immortal Coil: {T}, Exile two cards from your graveyard: Draw a card.
// If damage would be dealt to you, prevent that damage. Exile a card from your graveyard for each 1 damage prevented this way.
// When there are no cards in your graveyard, you lose the game.
pub fn card() -> CardDefinition {
    let graveyard = || ObjectFilter::card_in_graveyard().you_own();
    let exile = || Cost::ExileMatching(graveyard());
    CardDefinition::artifact(IMMORTAL_COIL, "Immortal Coil", "{2}{B}{B}")
        .with_ability(
            Ability::activated(vec![Cost::Tap, exile(), exile()], vec![], Effect::draw(1))
                .with_text("{T}, Exile two cards from your graveyard: Draw a card."),
        )
        // Rules 615.1 / 615.5: the additional effect's choice is asked as
        // the damage would be dealt; 615.12: none for unpreventable damage.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: None,
            amount: PreventionAmount::All,
            then: Some(Box::new(Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: graveyard(),
                    count: Amount::PreventedThisWay,
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ]))),
        }))
        // Rule 603.8: a state trigger.
        .with_ability(
            Ability::triggered(
                Trigger::State(Condition::Not(Box::new(Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(graveyard()),
                        what: Aggregate::Count,
                    },
                    n: 1,
                }))),
                vec![],
                Effect::LoseGame {
                    player: PlayerRef::Controller,
                },
            )
            .with_text("When there are no cards in your graveyard, you lose the game."),
        )
}
