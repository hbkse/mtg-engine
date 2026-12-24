use crate::ids::PERFECT_INTIMIDATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Perfect Intimidation: Choose one or both —
// • Target opponent exiles two cards from their hand.
// • Remove all counters from target creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PERFECT_INTIMIDATION, "Perfect Intimidation", "{3}{B}")
        .modal_choose(
            2,
            false,
            vec![
                (
                    vec![TargetSpec::opponent()],
                    // The opponent chooses the cards (rule 608.2d).
                    Effect::seq(vec![
                        Effect::choose_objects(
                            PlayerRef::Target(0),
                            ObjectFilter::card_in_hand().controlled_by_target(0),
                            2,
                        )
                        .named("chosen"),
                        Effect::exile(Objects::named("chosen")),
                    ]),
                ),
                (
                    vec![TargetSpec::creature()],
                    Effect::RemoveAllCounters(Objects::Target(0)),
                ),
            ],
        )
        .choosing_at_least(1)
}
