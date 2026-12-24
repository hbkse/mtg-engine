use crate::ids::SAVIOR_OF_OLLENBOCK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Savior of Ollenbock: Training (Whenever this creature attacks with another creature with greater power, put a +1/+1 counter on this creature.)
// Whenever this creature trains, exile up to one other target creature from the battlefield or creature card from a graveyard.
// When this creature leaves the battlefield, put the exiled cards onto the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SAVIOR_OF_OLLENBOCK, "Savior of Ollenbock", "{1}{W}{W}", &["Human", "Soldier"], 1, 2)
        .with_ability(Ability::training())
        .with_ability(
            Ability::triggered(
                Trigger::trains(),
                vec![TargetSpec::object(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::creature().other(),
                        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
                    ]),
                )
                .optional()],
                Effect::ExileWithSource(Objects::Target(0)),
            )
            .with_text("Whenever this creature trains, exile up to one other target creature from the battlefield or creature card from a graveyard."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                vec![],
                Effect::PutOntoBattlefield {
                    what: Objects::ExiledWithThis,
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            )
            .with_text("When this creature leaves the battlefield, put the exiled cards onto the battlefield under their owners' control."),
        )
}
