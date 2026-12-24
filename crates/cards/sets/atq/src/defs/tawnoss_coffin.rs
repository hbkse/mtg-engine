use crate::helpers::*;
use crate::ids::TAWNOSS_COFFIN;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Tawnos's Coffin: You may choose not to untap this artifact during your untap step.
// {3}, {T}: Exile target creature and all Auras attached to it. Note the number and kind of counters that were on that creature. When this artifact leaves the battlefield or becomes untapped, return that exiled card to the battlefield under its owner's control tapped with the noted number and kind of counters on it. If you do, return the other exiled cards to the battlefield under their owner's control attached to that permanent.
pub fn card() -> CardDefinition {
    let exiled = || ObjectFilter::in_zone(FilterZone::Exile).among(Objects::named("exiled"));
    let auras = || ObjectFilter::in_zone(FilterZone::Any).among(Objects::named("auras"));
    let back =
        |what: Objects, tapped: bool, attached_to: Option<Objects>| Effect::PutOntoBattlefield {
            what,
            owner_controls: true,
            under: None,
            attached_to,
            tapped,
            counters: vec![],
        };
    CardDefinition::artifact(TAWNOSS_COFFIN, "Tawnos's Coffin", "{4}")
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::call("creature", Objects::Target(0)),
                    Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any).among(Objects::Target(0)),
                        ObjectFilter::permanent().subtype("Aura").attached_to(
                            ObjectFilter::in_zone(FilterZone::Any).among(Objects::Target(0)),
                        ),
                    ])))
                    .named("exiled"),
                    Effect::call(
                        "auras",
                        Objects::Matching(
                            exiled().except(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .became(Objects::named("creature")),
                            ),
                        ),
                    ),
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                            Trigger::this_leaves(),
                            Trigger::becomes_untapped(ObjectFilter::attached_self()),
                        ]))),
                        Effect::seq(vec![
                            Effect::call("card", Objects::Matching(exiled().except(auras()))),
                            Effect::EntersWithCountersOf {
                                what: Objects::named("card"),
                                of: Objects::named("creature"),
                            },
                            back(Objects::named("card"), true, None).named("returned"),
                            Effect::when(
                                Condition::Matches {
                                    what: Objects::named("returned"),
                                    filter: ObjectFilter::permanent(),
                                },
                                back(
                                    Objects::named("auras"),
                                    false,
                                    Some(Objects::named("returned")),
                                ),
                            ),
                        ]),
                    ),
                ]),
            )
            .with_text("{3}, {T}: Exile target creature and all Auras attached to it. Note the number and kind of counters that were on that creature. When this artifact leaves the battlefield or becomes untapped, return that exiled card to the battlefield under its owner's control tapped with the noted number and kind of counters on it. If you do, return the other exiled cards to the battlefield under their owner's control attached to that permanent."),
        )
}
