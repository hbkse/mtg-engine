use crate::ids::WALL_OF_NETS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Wall of Nets: Defender (This creature can't attack.)
// At end of combat, exile all creatures blocked by this creature.
// When this creature leaves the battlefield, return all cards exiled with it to the battlefield under their owners' control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_NETS, "Wall of Nets", "{1}{W}{W}", &["Wall"], 0, 7)
        .with_keywords(&[Keyword::Defender])
        // Rule 511.2: it triggers only if this creature is still there.
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::EndOfCombat, Who::Any),
                vec![],
                Effect::ExileWithSource(Objects::Matching(
                    ObjectFilter::creature().blocked_by(ObjectFilter::attached_self()),
                )),
            )
            .with_text("At end of combat, exile all creatures blocked by this creature."),
        )
        // Rule 607.2a: linked to the ability above.
        .with_ability(
            Ability::triggered(
                Trigger::this_leaves(),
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
            .with_text("When this creature leaves the battlefield, return all cards exiled with it to the battlefield under their owners' control."),
        )
}
