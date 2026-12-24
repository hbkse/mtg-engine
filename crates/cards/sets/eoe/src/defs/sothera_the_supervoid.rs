use crate::helpers::*;
use crate::ids::SOTHERA_THE_SUPERVOID;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Sothera, the Supervoid: Whenever a creature you control dies, each opponent chooses a creature they control and exiles it.
// At the beginning of your end step, if a player controls no creatures, sacrifice Sothera, then put a creature card exiled with it onto the battlefield under your control with two additional +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SOTHERA_THE_SUPERVOID, "Sothera, the Supervoid", "{2}{B}{B}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::dies(creatures_you_control()),
                vec![],
                Effect::seq(vec![
                    // Rule 101.4: each opponent chooses in turn, then the
                    // chosen creatures are exiled at once, linked to Sothera
                    // (607.2a).
                    Effect::ForEachPlayer {
                        players: PlayerRef::EachOpponent,
                        effect: Box::new(Effect::ChooseObjects {
                            chooser: PlayerRef::ThatPlayer,
                            filter: ObjectFilter::creature().controlled_by_that_player(),
                            count: Amount::Fixed(1),
                            add_to_chosen: true,
                            per_type: false,
                            up_to: false,
                            together: vec![],
                        }),
                    }.named("chosen"),
                    Effect::ExileWithSource(Objects::named("chosen")),
                ]),
            )
            .with_text("Whenever a creature you control dies, each opponent chooses a creature they control and exiles it."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::ForAnyPlayer {
                    players: PlayerRef::EachPlayer,
                    condition: Box::new(Condition::AmountEquals {
                        amount: count(ObjectFilter::creature().controlled_by_that_player()),
                        n: 0,
                    }),
                },
                vec![],
                Effect::seq(vec![
                    // The card is chosen while Sothera is still there to be
                    // "exiled with" (rule 607.2a); nothing observable happens
                    // between the choice and the sacrifice.
                    Effect::choose_objects(
                        PlayerRef::Controller,
                        ObjectFilter::card_in_exile()
                            .with_type(CardType::Creature)
                            .exiled_with_source(),
                        1,
                    ).named("chosen"),
                    Effect::sacrifice(Objects::This),
                    Effect::PutOntoBattlefield {
                        what: Objects::named("chosen"),
                        owner_controls: false,
                        under: Some(PlayerRef::Controller),
                        attached_to: None,
                        tapped: false,
                        counters: vec![(CounterKind::PlusOnePlusOne, Amount::Fixed(2))],
                    },
                ]),
            )
            .with_text("At the beginning of your end step, if a player controls no creatures, sacrifice Sothera, then put a creature card exiled with it onto the battlefield under your control with two additional +1/+1 counters on it."),
        )
}
