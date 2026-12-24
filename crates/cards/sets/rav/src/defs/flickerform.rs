use crate::helpers::*;
use crate::ids::FLICKERFORM;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate};

// Flickerform: Enchant creature
// {2}{W}{W}: Exile enchanted creature and all Auras attached to it. At the beginning of the next end step, return that card to the battlefield under its owner's control. If you do, return the other cards exiled this way to the battlefield under their owners' control attached to that creature.
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    let exiled_this_way =
        || ObjectFilter::in_zone(FilterZone::Exile).among(Objects::named("exiled"));
    let auras_on_it = ObjectFilter::permanent()
        .subtype("Aura")
        .with(Predicate::AttachedTo(Box::new(ObjectFilter::attached())));
    CardDefinition::aura(FLICKERFORM, "Flickerform", "{1}{W}", ObjectFilter::creature()).with_ability(
        Ability::activated(
            vec![mana("{2}{W}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::call("enchanted", Objects::Attached),
                // Exiled together (one instruction).
                Effect::exile(Objects::Matching(
                    ObjectFilter::in_zone(FilterZone::Battlefield)
                        .any_of(vec![ObjectFilter::attached(), auras_on_it]),
                )).named("exiled"),
                // Rule 400.7j: "the other cards exiled this way" are those
                // other than the card the creature became; the delayed
                // trigger remembers them (603.7c) beside everything exiled.
                Effect::call("remembered", Objects::Matching(
                    exiled_this_way()
                        .except(any().became(Objects::named("enchanted"))),
                )),
                at_next_end_step(Effect::seq(vec![
                    // Rule 603.7c: "that card", if it's still in exile (a
                    // token creature has ceased to exist).
                    Effect::PutOntoBattlefield {
                        what: Objects::Matching(
                            exiled_this_way()
                                .except(any().among(Objects::named("remembered"))),
                        ),
                        owner_controls: true,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }.named("entered"),
                    // Rule 303.4f: attached to that creature; an Aura that
                    // can't enchant it stays exiled (303.4i).
                    Effect::when(
                        Condition::Matches {
                            what: Objects::named("entered"),
                            filter: ObjectFilter::permanent(),
                        },
                        Effect::PutOntoBattlefield {
                            what: Objects::named("remembered"),
                            owner_controls: true,
                            under: None,
                            attached_to: Some(Objects::named("entered")),
                            tapped: false,
                            counters: vec![],
                        },
                    ),
                ])),
            ]),
        )
        .with_text("{2}{W}{W}: Exile enchanted creature and all Auras attached to it. At the beginning of the next end step, return that card to the battlefield under its owner's control. If you do, return the other cards exiled this way to the battlefield under their owners' control attached to that creature."),
    )
}
