use crate::helpers::*;
use crate::ids::STONESPEAKER_CRYSTAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stonespeaker Crystal: {T}: Add {C}{C}.
// {2}, {T}, Sacrifice this artifact: Exile any number of target players' graveyards. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(STONESPEAKER_CRYSTAL, "Stonespeaker Crystal", "{4}")
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Fixed(
            vec![ManaType::Colorless; 2],
        ))))
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::player().any_number()],
                Effect::seq(vec![
                    // At once (603.2c); a player not targeted matches nothing.
Effect::exile(Objects::Matching(ObjectFilter::card_in_graveyard().any_of(vec![
    ObjectFilter::card_in_graveyard().controlled_by_target(0),
    ObjectFilter::card_in_graveyard().controlled_by_target(1),
]))),
                    Effect::draw(1),
                ]),
            )
            .with_text("{2}, {T}, Sacrifice this artifact: Exile any number of target players' graveyards. Draw a card."),
        )
}
