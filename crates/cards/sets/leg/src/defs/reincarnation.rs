use crate::ids::REINCARNATION;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Reincarnation: Choose target creature. When that creature dies this turn, return a creature card from its owner's graveyard to the battlefield under the control of that creature's owner.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REINCARNATION, "Reincarnation", "{1}{G}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::delayed(
            DelayedAt::LeavesBattlefield {
                target: Objects::Target(0),
                to_graveyard: true,
                to_exile: false,
                elsewhere: false,
            },
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::GraveyardOf(PlayerRef::OwnerOfTarget(0)),
                    filter: ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    min: 1,
                    max: 1,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: false,
                    counters: vec![],
                    under: Some(PlayerRef::OwnerOfTarget(0)),
                    attached_to: None,
                },
            ]),
        )
        .this_turn(),
    )
}
