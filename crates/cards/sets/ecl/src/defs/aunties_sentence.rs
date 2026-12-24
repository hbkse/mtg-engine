use crate::ids::AUNTIES_SENTENCE;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Auntie's Sentence: Choose one —
// • Target opponent reveals their hand. You choose a nonland permanent card from it. That player discards that card.
// • Target creature gets -2/-2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AUNTIES_SENTENCE, "Auntie's Sentence", "{1}{B}").modal(vec![
        (
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                // Rule 110.4: the nonland permanent types.
                filter: ObjectFilter::card_in_hand().any_type(&[
                    Artifact,
                    Creature,
                    Enchantment,
                    Planeswalker,
                    Battle,
                ]),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ),
        (vec![TargetSpec::creature()], Effect::pump(0, -2, -2)),
    ])
}
