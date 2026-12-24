use crate::helpers::*;
use crate::ids::ABANDON_HOPE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Abandon Hope: As an additional cost to cast this spell, discard X cards.
// Look at target opponent's hand and choose X cards from it. That player discards those cards.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::sorcery(ABANDON_HOPE, "Abandon Hope", "{X}{1}{B}")
        .with_ability(Ability::AdditionalCost(Cost::DiscardX))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::LookAt {
                    what: Objects::Matching(hand()),
                    player: PlayerRef::Controller,
                },
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: hand(),
                    count: Amount::X,
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::DiscardObjects(Objects::named("chosen")),
            ]),
        )
}
