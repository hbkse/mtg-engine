use crate::ids::QUICKBEAM_UPSTART_ENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quickbeam, Upstart Ent: Whenever Quickbeam or another Treefolk you control enters, up to two target creatures each get +2/+2 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUICKBEAM_UPSTART_ENT,
        "Quickbeam, Upstart Ent",
        "{4}{G}{G}",
        &["Treefolk"],
        5,
        6,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().any_of(vec![
                ObjectFilter::attached_self(),
                ObjectFilter::permanent().subtype("Treefolk").other(),
            ])),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(2),
                    toughness: Amount::Fixed(2),
                },
                Effect::gain_keyword(Objects::EachTarget, Keyword::Trample),
            ]),
        )
        .with_text("Whenever Quickbeam or another Treefolk you control enters, up to two target creatures each get +2/+2 and gain trample until end of turn."),
    )
}
