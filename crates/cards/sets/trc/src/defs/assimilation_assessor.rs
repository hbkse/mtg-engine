use crate::ids::ASSIMILATION_ASSESSOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Assimilation Assessor: When this creature enters, exile target opponent's graveyard.
// Whenever this creature attacks, assimilate a creature card exiled with it. (Put it onto the battlefield under your control with a +1/+1 counter. It's a Borg artifact creature and loses all other creature types.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ASSIMILATION_ASSESSOR,
        "Assimilation Assessor",
        "{4}{B}",
        &["Borg"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            // Rule 607.2a: exiled with this creature.
            Effect::ExileWithSource(Objects::Matching(
                ObjectFilter::card_in_graveyard().controlled_by_target(0),
            )),
        )
        .with_text("When this creature enters, exile target opponent's graveyard."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::seq(vec![
                Effect::choose_objects(
                    PlayerRef::Controller,
                    ObjectFilter::card_in_exile()
                        .with_type(CardType::Creature)
                        .exiled_with_source(),
                    1,
                )
                .named("chosen"),
                // Rule 701.72b.
                Effect::assimilate_card(Objects::named("chosen")),
            ]),
        )
        .with_text("Whenever this creature attacks, assimilate a creature card exiled with it."),
    )
}
