use crate::helpers::*;
use crate::ids::NEERDIV_DEVIOUS_DIVER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Neerdiv, Devious Diver: Whenever Neerdiv becomes tapped, target player mills cards equal to its power.
// Whenever you cast a spell from your graveyard or activate an ability of a card in your graveyard, draw a card and put a +1/+1 counter on Neerdiv.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NEERDIV_DEVIOUS_DIVER,
        "Neerdiv, Devious Diver",
        "{2}{U}",
        &["Merfolk", "Rogue"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached_self()),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("Whenever Neerdiv becomes tapped, target player mills cards equal to its power."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                // A card in your graveyard is one you own (404.2).
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell()
                        .cast_from(FilterZone::Graveyard)
                        .you_own(),
                ),
                // Any activated ability, a mana ability too (602.1, 605.1a).
                Trigger::On(
                    EventFilter::new(EventKind::AbilityActivated)
                        .by(Who::You)
                        .source(ObjectFilter::card_in_graveyard().you_own())
                        .with(EventPredicate::IncludingManaAbilities),
                ),
            ]),
            vec![],
            Effect::seq(vec![Effect::draw(1), plus_one_counter(Objects::This)]),
        )
        .with_text("Whenever you cast a spell from your graveyard or activate an ability of a card in your graveyard, draw a card and put a +1/+1 counter on Neerdiv."),
    )
}
