use crate::helpers::*;
use crate::ids::LAZAV_WEARER_OF_FACES;
use mtg_engine_core::ability::{Ability, CopyExceptions, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Lazav, Wearer of Faces: Whenever Lazav attacks, exile target card from a graveyard, then investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a Clue, you may have Lazav become a copy of a creature card exiled with it until end of turn.
pub fn card() -> CardDefinition {
    let exiled_creatures = || {
        ObjectFilter::card_in_exile()
            .exiled_with_source()
            .with_type(CardType::Creature)
    };
    CardDefinition::creature(
        LAZAV_WEARER_OF_FACES,
        "Lazav, Wearer of Faces",
        "{U}{B}",
        &["Shapeshifter", "Detective"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::seq(vec![
                // Rule 607.2a: "exiled with it".
                Effect::ExileWithSource(Objects::Target(0)),
                Effect::investigate(),
            ]),
        )
        .with_text("Whenever Lazav attacks, exile target card from a graveyard, then investigate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
            ),
            vec![],
            Effect::when(
                Condition::AmountAtLeast {
                    amount: count(exiled_creatures()),
                    n: 1,
                },
                Effect::Optional {
                    effect: Box::new(Effect::seq(vec![
                        Effect::choose_objects(PlayerRef::Controller, exiled_creatures(), 1).named("chosen"),
                        Effect::BecomeCopy {
                            what: Objects::This,
                            of: Objects::named("chosen"),
                            except: CopyExceptions::default(),
                            keep_this_ability: false,
                            until_end_of_turn: true,
                        },
                    ])),
                },
            ),
        )
        .with_text("Whenever you sacrifice a Clue, you may have Lazav become a copy of a creature card exiled with it until end of turn."),
    )
}
