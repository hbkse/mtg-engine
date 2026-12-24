use crate::helpers::*;
use crate::ids::DESCENT_INTO_MADNESS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter};

// Descent into Madness: At the beginning of your upkeep, put a despair counter on this enchantment, then each player exiles X permanents they control and/or cards from their hand, where X is the number of despair counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DESCENT_INTO_MADNESS, "Descent into Madness", "{3}{B}{B}").with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, named("despair"), 1),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                            ObjectFilter::permanent().controlled_by_that_player(),
                            ObjectFilter::card_in_hand().owned_by(ControllerFilter::ThatPlayer),
                        ]),
                        count: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(named("despair")),
                        },
                        add_to_chosen: true,
                        per_type: false,
                        up_to: false,
                        together: vec![],
                    }),
                }.named("chosen"),
                Effect::exile(Objects::named("chosen")),
            ]),
        )
        .with_text("At the beginning of your upkeep, put a despair counter on this enchantment, then each player exiles X permanents they control and/or cards from their hand, where X is the number of despair counters on this enchantment."),
    )
}
