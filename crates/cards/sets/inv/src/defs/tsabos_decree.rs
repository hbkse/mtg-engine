use crate::ids::TSABOS_DECREE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Tsabo's Decree: Choose a creature type. Target player reveals their hand and discards all creature cards of that type. Then destroy all creatures of that type that player controls. They can't be regenerated.
pub fn card() -> CardDefinition {
    let hand = || ObjectFilter::card_in_hand().controlled_by_target(0);
    CardDefinition::instant(TSABOS_DECREE, "Tsabo's Decree", "{5}{B}").spell(
        vec![TargetSpec::player()],
        Effect::seq(vec![
            // Rule 608.2d: chosen as it resolves.
            Effect::ChooseCreatureType,
            Effect::Reveal(Objects::Matching(hand())),
            Effect::DiscardObjects(Objects::Matching(
                hand()
                    .with(Predicate::Type(vec![CardType::Creature]))
                    .chosen_type(),
            )),
            Effect::destroy_no_regeneration(Objects::Matching(
                ObjectFilter::creature()
                    .chosen_type()
                    .controlled_by_target(0),
            )),
        ]),
    )
}
