use crate::ids::GLYPH_OF_REINCARNATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{ControllerFilter, FilterZone, ObjectFilter, Predicate, TargetSpec};
use mtg_engine_core::turn::Step;

// Glyph of Reincarnation: Cast this spell only after combat.
// Destroy all creatures that were blocked by target Wall this turn. They can't be regenerated. For each creature that died this way, put a creature card from the graveyard of the player who controlled that creature the last time it became blocked by that Wall onto the battlefield under its owner's control.
pub fn card() -> CardDefinition {
    // "After combat" (rule 506.1: the combat phase is over).
    let after_combat = Condition::Any(vec![
        Condition::DuringStep(Step::PostcombatMain),
        Condition::DuringStep(Step::End),
        Condition::DuringStep(Step::Cleanup),
    ]);
    // A creature is blocked only while it attacks, so the player who controlled
    // it as the Wall blocked it is the active player (rule 508.1a).
    CardDefinition::instant(GLYPH_OF_REINCARNATION, "Glyph of Reincarnation", "{G}")
        .with_ability(Ability::CastOnly(after_combat))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Wall"),
            )],
            Effect::seq(vec![
                Effect::destroy_no_regeneration(Objects::Matching(ObjectFilter::creature().with(
                    Predicate::BlockedByThisTurn(Box::new(
                        ObjectFilter::in_zone(FilterZone::Any).among(Objects::Target(0)),
                    )),
                ))),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_graveyard()
                        .with_type(CardType::Creature)
                        .controlled_by(ControllerFilter::ActivePlayer),
                    count: Amount::CountEvents {
                        event: EventFilter::dies(ObjectFilter::creature()),
                        window: Window::ThisResolution,
                    },
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: true,
                    tapped: false,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
}
