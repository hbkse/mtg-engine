use crate::helpers::*;
use crate::ids::DAI_LI_INDOCTRINATION;
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dai Li Indoctrination: Choose one —
// • Target opponent reveals their hand. You choose a nonland permanent card from it. That player discards that card.
// • Earthbend 2. (Target land you control becomes a 0/0 creature with haste that's still a land. Put two +1/+1 counters on it. When it dies or is exiled, return it to the battlefield tapped.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DAI_LI_INDOCTRINATION, "Dai Li Indoctrination", "{1}{B}")
        .with_subtypes(&["Lesson"])
        .modal(vec![
            (
                vec![TargetSpec::opponent()],
                // Rule 701.9a: a card chosen from a hand into the graveyard
                // is discarded.
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::HandOf(PlayerRef::Target(0)),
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
            (vec![land_you_control()], Effect::earthbend(0, 2)),
        ])
}
