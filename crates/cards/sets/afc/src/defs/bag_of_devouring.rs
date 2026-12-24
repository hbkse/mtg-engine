use crate::helpers::*;
use crate::ids::BAG_OF_DEVOURING;
use mtg_engine_core::ability::Who;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Bag of Devouring: Whenever you sacrifice another nontoken artifact or creature, exile it.
// {2}, {T}, Sacrifice another artifact or creature: Draw a card.
// {3}, {T}, Sacrifice this artifact: Roll a d10. Return up to X cards from among cards exiled with this artifact to their owners' hands, where X is the result.
pub fn card() -> CardDefinition {
    let artifact_or_creature = || {
        ObjectFilter::permanent()
            .any_type(&[CardType::Artifact, CardType::Creature])
            .other()
    };
    // "Return up to X cards", where X is the result (rule 706.4).
    let return_up_to_x = Effect::seq(vec![
        Effect::roll_die(10, vec![]).named("result"),
        Effect::ChooseObjects {
            chooser: PlayerRef::Controller,
            filter: ObjectFilter::card_in_exile().exiled_with_source(),
            count: Amount::named("result"),
            add_to_chosen: false,
            per_type: false,
            up_to: true,
            together: vec![],
        }
        .named("chosen"),
        Effect::ReturnToHand(Objects::named("chosen")),
    ]);
    CardDefinition::artifact(BAG_OF_DEVOURING, "Bag of Devouring", "{B}")
        .with_ability(
            Ability::triggered(
                Trigger::On(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(artifact_or_creature().token(false)),
                ),
                vec![],
                // Only if it's still in the graveyard (rule 400.7). Rule
                // 607.2a: linked to the last ability.
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::in_zone(FilterZone::Graveyard),
                    },
                    Effect::ExileWithSource(Objects::Triggering),
                ),
            )
            .with_text("Whenever you sacrifice another nontoken artifact or creature, exile it."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(artifact_or_creature().you_control()),
                ],
                vec![],
                Effect::draw(1),
            )
            .with_text("{2}, {T}, Sacrifice another artifact or creature: Draw a card."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![],
                return_up_to_x,
            )
            .with_text("{3}, {T}, Sacrifice this artifact: Roll a d10. Return up to X cards from among cards exiled with this artifact to their owners' hands, where X is the result."),
        )
}
