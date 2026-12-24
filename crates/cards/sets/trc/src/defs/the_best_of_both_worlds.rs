use crate::helpers::*;
use crate::ids::THE_BEST_OF_BOTH_WORLDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{Predicate, TargetSpec};

// The Best of Both Worlds: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Assimilate target nonartifact creature an opponent controls. (Gain control of it and put a +1/+1 counter on it. It's a Borg artifact creature and loses all other creature types.)
// II — Artifact creatures you control get +2/+2 until end of turn.
// III — Exile the Borg assimilated with this Saga, then return it to the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    let artifact_creatures =
        || creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]));
    CardDefinition::saga(
        THE_BEST_OF_BOTH_WORLDS,
        "The Best of Both Worlds",
        "{4}{W}{U}",
    )
    .with_ability(
        Ability::chapter(
            &[1],
            vec![TargetSpec::object(
                opponents_creature().not_type(CardType::Artifact),
            )],
            Effect::seq(vec![
                Effect::assimilate(Objects::Target(0)),
                // Rule 607.2: linked to the third chapter ability.
                Effect::Link(Objects::Target(0)),
            ]),
        )
        .with_text("I — Assimilate target nonartifact creature an opponent controls."),
    )
    .with_ability(
        Ability::chapter(
            &[2],
            vec![],
            Effect::pump(Objects::Matching(artifact_creatures()), 2, 2),
        )
        .with_text("II — Artifact creatures you control get +2/+2 until end of turn."),
    )
    .with_ability(
        Ability::chapter(
            &[3],
            vec![],
            Effect::seq(vec![
                // Whatever it is and whoever controls it by now.
                Effect::exile(Objects::LinkedToThis).named("exiled"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("exiled"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                },
            ]),
        )
        .with_text("III — Exile the Borg assimilated with this Saga, then return it to the battlefield under its owner's control."),
    )
}
